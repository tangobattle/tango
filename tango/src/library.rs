//! The library as the app uses it: the folders scanned, the selection
//! made in them, and the save it comes to read for showing.

use crate::config::Config;
use std::path::{Path, PathBuf};
use tango_gamesupport_common_dataview::model::{self, SaveModel};
use tango_library::loadout::{self, Selection};
use tango_library::patch::{self, VersionKey};
use tango_library::rom::GameRef;
use tango_library::storage::Storage;
use tango_library::{game, save, Catalog};
use unic_langid::LanguageIdentifier;

/// Where the files are: the file system on a desktop; in a browser, the
/// page's own store (see [`crate::web::storage`]).
#[cfg(not(target_arch = "wasm32"))]
pub static STORAGE: tango_library::storage::StdStorage = tango_library::storage::StdStorage;
#[cfg(target_arch = "wasm32")]
pub static STORAGE: crate::web::storage::Shared = crate::web::storage::Shared;

/// A save of the family chosen, for the list.
pub struct SaveEntry {
    pub game: GameRef,
    pub path: PathBuf,
    /// Its ROM is in the library.
    pub owned: bool,
}

/// A family of games: what the chooser offers.
pub struct FamilyEntry {
    pub family: &'static str,
    pub owned: bool,
    pub saves: usize,
}

pub struct Library {
    pub catalog: Catalog,
    pub selection: Selection,
    pub model: Option<SaveModel>,
    /// The save's file as it was when it was read: a game played, or
    /// another app, writes a new one.
    file: Vec<u8>,
    /// The save read may not be what the selection would read now: a patch
    /// it was read without has arrived.
    stale: bool,
}

type ModelKey = (GameRef, PathBuf, Option<VersionKey>);

impl Library {
    pub fn new() -> Library {
        Library {
            catalog: Catalog::new(),
            selection: Selection::default(),
            model: None,
            file: vec![],
            stale: false,
        }
    }

    /// The families there are: those with a ROM first, the language's own
    /// before the others, and else in the series' order.
    pub fn families(&self, lang: &LanguageIdentifier) -> Vec<FamilyEntry> {
        let roms = self.catalog.roms.read();
        let mut out: Vec<FamilyEntry> = vec![];
        for family in game::GAMES.iter().map(|g| g.family_and_variant().0) {
            if out.iter().any(|f| f.family == family) {
                continue;
            }
            out.push(FamilyEntry {
                family,
                owned: game::games_in_family(family).any(|g| roms.contains_key(&g)),
                saves: self.saves_of(family).len(),
            });
        }
        out.sort_by_key(|f| (!f.owned, !game::family_matches_language(lang, f.family)));
        out
    }

    fn saves_of(&self, family: &str) -> Vec<(GameRef, PathBuf)> {
        let saves = self.catalog.saves.read();
        let mut out: Vec<(GameRef, PathBuf)> = vec![];
        for game in game::games_in_family(family) {
            for scanned in saves.get(&game).into_iter().flatten() {
                if !out.iter().any(|(_, path)| *path == scanned.path) {
                    out.push((game, scanned.path.clone()));
                }
            }
        }
        out
    }

    /// The saves of the family chosen, in the order the picker has them.
    pub fn saves(&self, config: &Config) -> Vec<SaveEntry> {
        let Some(family) = self.selection.family() else {
            return vec![];
        };
        let folder = config.library.saves_path();
        let mut saves = self.saves_of(family);
        saves.sort_by(|a, b| save::picker_order(&folder, (a.0, &a.1), (b.0, &b.1)));
        let roms = self.catalog.roms.read();
        saves
            .into_iter()
            .map(|(game, path)| SaveEntry {
                owned: roms.contains_key(&game),
                game,
                path,
            })
            .collect()
    }

    /// The first scan is in: what was chosen last time is chosen again, or
    /// the first game there is a save of.
    pub fn scanned_first(&mut self, config: &Config, lang: &LanguageIdentifier) {
        self.selection.restore(&config.library, &self.catalog);
        if self.selection.family().is_none() {
            let families = self.families(lang);
            let first = families.iter().find(|f| f.owned && f.saves > 0);
            if let Some(entry) = first.or_else(|| families.iter().find(|f| f.owned)) {
                self.selection.pick_family(entry.family, &self.catalog, &config.library);
            }
        }
        self.load(config);
    }

    fn wanted(&self) -> Option<ModelKey> {
        let patch = self.selection.patch().map(|(n, v)| (n.to_owned(), v.clone()));
        Some((self.selection.game()?, self.selection.save()?.to_path_buf(), patch))
    }

    /// Read the save the selection names, unless that is what is read
    /// already and its file is still the same.
    pub fn load(&mut self, config: &Config) {
        let Some((game, path, patch)) = self.wanted() else {
            self.model = None;
            return;
        };
        let save = {
            let saves = self.catalog.saves.read();
            let scanned = saves.get(&game).and_then(|s| s.iter().find(|s| s.path == path));
            scanned.map(|s| s.save.clone_box())
        };
        let file = save.as_ref().map(|s| s.to_sram_dump()).unwrap_or_default();
        let same = |m: &SaveModel| {
            let of = m.patch.as_ref().map(|p| (p.name.clone(), p.version.clone()));
            m.game == game && m.save_path == path && of == patch && file == self.file
        };
        if !std::mem::take(&mut self.stale) && self.model.as_ref().is_some_and(same) {
            return;
        }
        self.model = None;
        if !self.catalog.roms.read().contains_key(&game) {
            return;
        }
        let Some(save) = save else {
            // It was there and is gone.
            self.selection.clear_save();
            return;
        };
        let patch = patch.as_ref().map(|(name, version)| (name.as_str(), version));
        let resolver = self.catalog.resolver(&STORAGE, &config.library);
        self.file = file;
        self.model = resolver
            .preview(game, path, save, patch)
            .inspect_err(|e| log::warn!("the save can't be shown: {e}"))
            .ok()
            .map(model::from_prepared);
    }

    /// Read the save again at the next [`Library::load`], whatever it is.
    pub fn read_again(&mut self) {
        self.stale = true;
    }

    /// The patches there are for the family chosen, and whether each is
    /// here already.
    pub fn patches(&self, config: &Config) -> Vec<(String, bool)> {
        let Some(family) = self.selection.family() else {
            return vec![];
        };
        let games: Vec<GameRef> = game::games_in_family(family).collect();
        let patches = self.catalog.patches.read();
        loadout::patch_names_for(&patches, &games, &config.library.favorite_patches)
            .into_iter()
            .map(|name| {
                let here = patches.installed.contains_key(&name);
                (name, here)
            })
            .collect()
    }

    /// The versions of the patch chosen that support the game, newest
    /// first, and whether each is here already.
    pub fn versions(&self) -> Vec<(semver::Version, bool)> {
        let Some(name) = self.selection.patch_name() else {
            return vec![];
        };
        let patches = self.catalog.patches.read();
        let supports = |v: &semver::Version| match self.selection.game() {
            Some(game) => patches.supported_games(name, v).contains(&game),
            None => true,
        };
        let mut versions: Vec<semver::Version> = patches.versions(name).into_keys().filter(supports).collect();
        versions.sort_by(|a, b| b.cmp(a));
        versions
            .into_iter()
            .map(|v| {
                let here = patches.is_installed(name, &v);
                (v, here)
            })
            .collect()
    }

    /// The patch chosen, if it isn't here and can be fetched.
    pub fn missing_patch(&self) -> Option<(VersionKey, tango_patch::index::Entry)> {
        let (name, version) = self.selection.patch()?;
        let patches = self.catalog.patches.read();
        if patches.is_installed(name, version) {
            return None;
        }
        let entry = patches.entry(name, version)?.clone();
        Some(((name.to_owned(), version.clone()), entry))
    }

    /// What a new save can start from: for each game of the family there
    /// is a ROM of (and the patch chosen supports), its templates.
    pub fn templates(&self) -> Vec<(GameRef, String)> {
        let Some(family) = self.selection.family() else {
            return vec![];
        };
        let supported = self.selection.patch_supported_games(&self.catalog);
        let roms = self.catalog.roms.read();
        let patches = self.catalog.patches.read();
        let mut out = vec![];
        for game in game::games_in_family(family) {
            if !roms.contains_key(&game) || supported.as_ref().is_some_and(|s| !s.contains(&game)) {
                continue;
            }
            let templates = save::templates(game, &patches, self.selection.patch());
            out.extend(templates.into_iter().map(|(name, _)| (game, name)));
        }
        out
    }

    /// Make a save of `template`, and choose it.
    pub fn create(
        &mut self,
        config: &Config,
        game: GameRef,
        template: &str,
        name: &str,
    ) -> Result<PathBuf, save::Error> {
        let template = {
            let patches = self.catalog.patches.read();
            save::template(game, &patches, self.selection.patch(), template)
        };
        let template = template.ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
        let path = save::create(&STORAGE, &config.library.saves_path(), name, template.as_ref())?;
        self.selection.adopt_created_save(game, path.clone(), &self.catalog);
        Ok(path)
    }
}

/// A save's name as the list has it: its path in the saves folder, less
/// what kind of file it is.
pub fn save_name(config: &Config, path: &Path) -> String {
    let within = path.strip_prefix(config.library.saves_path()).unwrap_or(path);
    let parts: Vec<String> = within
        .with_extension("")
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    parts.join("/")
}

/// Scan what Play is made of, off the window's thread.
pub async fn scan(catalog: Catalog, config: tango_library::config::Config) {
    let listings = Catalog::list(&STORAGE, &config).await;
    let scan = move || catalog.rescan_library(&STORAGE as &dyn Storage, &config, &listings);
    if crate::host::blocking(scan).await.is_none() {
        log::error!("the library wasn't scanned");
    }
}

/// Read what replays there are, off the window's thread.
pub async fn scan_replays(catalog: Catalog, config: tango_library::config::Config) {
    let listing = STORAGE.list(&[config.replays_path()]).await;
    let scan = move || catalog.rescan_replays(&STORAGE as &dyn Storage, &listing);
    if crate::host::blocking(scan).await.is_none() {
        log::error!("the replays weren't read");
    }
}

/// How a patch's download goes.
pub enum Fetching {
    Progress(patch::Progress),
    /// It ended: with the package written (true), or let go (false).
    Done(Result<bool, patch::Error>),
}

/// Fetch a patch, telling `tell` how it goes, until `stop` says to stop.
pub async fn fetch_patch(
    url: String,
    folder: PathBuf,
    (name, version): VersionKey,
    entry: tango_patch::index::Entry,
    tell: tokio::sync::mpsc::UnboundedSender<Fetching>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    let http = crate::host::http();
    let progress = {
        let tell = tell.clone();
        move |p| !stop.load(std::sync::atomic::Ordering::Relaxed) && tell.send(Fetching::Progress(p)).is_ok()
    };
    let got = patch::download(&http, &STORAGE, &url, &folder, &name, &version, &entry, progress).await;
    // (Nobody may be listening any more: the window closed.)
    let _ = tell.send(Fetching::Done(got.map(|o| matches!(o, patch::Outcome::Installed))));
}
