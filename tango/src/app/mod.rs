//! The app: what is on the screen, and what a key, a click or a finished
//! piece of work does to it.

mod about;
mod analysis;
mod edit;
mod fight;
#[cfg(not(desktop))]
mod files;
mod link;
mod patches;
#[cfg(desktop)]
mod presence;
mod replays;
mod running;
mod scrub;
mod settings;
mod update;
mod welcome;

use crate::bindings::Button;
use crate::config::Config;
use crate::i18n::{self, Script};
use crate::input::{self, Action, Pads};
use crate::library::{self, Library, STORAGE};
use crate::nav::{App as _, Did, Direction, Key, Nav, Rect, Tango};
use crate::session::Kind;
use crate::{build_view, fonts, t};
use i_slint_backend_winit::winit;
use slint::{ComponentHandle, Image};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Duration;
use tango_gamesupport_common_ui::{Build, Copied};
use tango_library::patch::{Download, Downloads};
use tango_library::rom::GameRef;
use tango_library::{game, save};
use tango_ui::Part;
use tango_ui::{Control, Hint, PadButton, PickRow, Screen, Shell, Sign, Theme, Tr};
use tango_window::{AppWindow, GameTile, LobbyView, PlayState, PlayView, SaveRow, Stat};
use web_time::Instant;

/// How often the repository is asked for new patches.
const PATCH_CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// What is open over the screen.
enum Over {
    Nothing,
    Games,
    /// On a phone, the game's saves.
    Saves,
    Pick(Pick),
    Ask(Ask),
}

/// A list being picked from, with what its rows stand for.
#[derive(Clone)]
enum Pick {
    /// In a lobby, the game's saves: each by its place in the list.
    Save,
    /// The versions the list of saves can be narrowed to (or all).
    SaveVersion(Vec<Option<GameRef>>),
    Patch(Vec<Option<String>>),
    Version(Vec<semver::Version>),
    SaveMenu(Vec<SaveAct>),
    Template(Vec<(GameRef, String)>),
    /// In training, how the opponent's screen shows.
    OpponentView,
    // The settings' lists.
    Language,
    DataFolder,
    DsStacking,
    DsPrimary,
    Relay,
    Theme,
    Accent,
    WindowSize,
    UiScale,
    VideoFilter,
    /// In the save editor, what its library is sorted by.
    Sort,
    /// What to do with the bindings in one of the controls' cells.
    Binding(usize),
    /// On the Patches screen, the patch's versions.
    PatchVersion(Vec<semver::Version>),
    /// On the Replays screen, the games to show (or all) and when from.
    ReplayGame(Vec<Option<String>>),
    ReplayWhen,
    /// A render's scale: 0 as it is, else 1 to 10.
    RenderScale,
    /// In the editor, what each row changes.
    Edit(Vec<tango_gamesupport_common_dataview::model::Edit>),
}

/// A question.
enum Ask {
    New {
        game: GameRef,
        template: String,
    },
    Duplicate,
    Rename,
    Delete,
    /// Not a question: what went wrong, said.
    Told,
    /// How a match came out; and its replay, to watch.
    Results(Option<PathBuf>),
    /// Whether to forget a save's edits.
    Discard,
    /// Whether to save a build that breaks its game's rules.
    SaveAnyway,
    /// Whether to update the app; and, as that happens, how far it got.
    #[cfg_attr(not(desktop), allow(dead_code))]
    Update,
    /// Whether to leave the match being fought.
    Disconnect,
}

/// What the save's menu offers.
#[derive(Clone, Copy)]
enum SaveAct {
    Training,
    Solo,
    OpenFolder,
    Duplicate,
    Rename,
    Delete,
}

pub struct App {
    me: Weak<RefCell<App>>,
    ui: AppWindow,
    nav: Nav,
    pads: Pads,
    modifiers: winit::keyboard::ModifiersState,
    /// An input method is putting a word together: the keys are its.
    composing: bool,
    in_front: bool,
    config: Config,
    faces: fonts::Faces,
    library: Library,
    screen: Screen,
    over: Over,
    /// The first scan is in.
    scanned: bool,
    scanning: bool,
    /// Asked for while one ran: files came in that it may have missed.
    scan_again: bool,
    /// A save that came in, to choose once the scan has it.
    #[cfg(not(desktop))]
    choose_when_scanned: Option<(GameRef, PathBuf)>,
    families: Vec<library::FamilyEntry>,
    /// Each family's logos, by the version they are of, in its order.
    logos: HashMap<&'static str, Vec<(u8, Image)>>,
    /// The saves listed: the family's that the search finds.
    saves: Vec<library::SaveEntry>,
    save_search: String,
    /// The version whose saves are listed on the screen, if not all are.
    save_version: Option<GameRef>,
    /// How many there are without it.
    saves_total: usize,
    /// The build's tab, by what it is: it stays as another save is chosen.
    tab: Option<build_view::Tab>,
    grouped: bool,
    /// The save editor has the chips of the game's other versions too.
    other_versions: bool,
    downloads: Downloads,
    fight: fight::Fight,
    editing: Option<edit::Editing>,
    patches: patches::Patches,
    replays: replays::Replays,
    clipboard: tayne::clipboard::Clipboard,
    copied: slint::Timer,
    /// The name being typed in a question.
    name: String,
    /// What plays the games' sound.
    audio: Option<audial::Output>,
    playing: Option<running::Playing>,
    games_begun: u64,
    /// The cell of the controls a key or a pad's button is asked for in.
    capturing: Option<(usize, tayne::controls::Asking<Button>)>,
    /// Streamer mode: the build shown because it was asked for.
    reviewed: Option<String>,
    /// Whether there is a newer version of the app, and what of it.
    update: update::Update,
    /// Where the focus was when it was last settled.
    settled: Option<Key>,
    /// The move key held down, and what it does.
    key_held: input::Held<winit::keyboard::PhysicalKey>,
    key_action: Option<Action>,
    /// Whether the focused setting was taken, as the hints last said.
    grabbed: bool,
    /// Discord, what it shows of the player, and when what they play began.
    #[cfg(desktop)]
    discord: crate::discord::Client,
    #[cfg(desktop)]
    presence: slint::Timer,
    #[cfg(desktop)]
    began_at: Option<std::time::SystemTime>,
    /// What asks the repository for new patches, now and then.
    patch_clock: slint::Timer,
    /// The nickname being typed on the first run.
    welcome_name: String,
    /// Whether a match's link panel is open.
    link_open: bool,
    /// What is held on the settings, for the bindings to show.
    settings_held: tayne::input::Down,
    about: about::About,
}

impl App {
    pub fn new(ui: AppWindow, config: Config) -> Rc<RefCell<App>> {
        let audio = crate::audio::output::open(config.host.volume)
            .inspect_err(|e| log::error!("no sound: {e}"))
            .ok();
        let app = Rc::new_cyclic(|me: &Weak<RefCell<App>>| {
            // (A control came, went or moved: the focus is settled once,
            // when the UI is done with what it is doing.)
            let due = Rc::new(Cell::new(false));
            let wake = {
                let me = me.clone();
                move || {
                    if due.replace(true) {
                        return;
                    }
                    let (me, due) = (me.clone(), due.clone());
                    slint::Timer::single_shot(Duration::ZERO, move || {
                        due.set(false);
                        with(&me, |app| app.settle());
                    });
                }
            };
            let update = update::Update::new(config.host.allow_prerelease_upgrades);
            RefCell::new(App {
                me: me.clone(),
                ui,
                nav: Nav::waking(wake),
                pads: Pads::new(),
                modifiers: Default::default(),
                composing: false,
                in_front: true,
                config,
                faces: fonts::Faces::register(),
                library: Library::new(),
                screen: Screen::Play,
                over: Over::Nothing,
                scanned: false,
                scanning: false,
                scan_again: false,
                #[cfg(not(desktop))]
                choose_when_scanned: None,
                families: vec![],
                logos: HashMap::new(),
                saves: vec![],
                save_search: String::new(),
                save_version: None,
                saves_total: 0,
                tab: None,
                grouped: false,
                other_versions: false,
                downloads: Downloads::new(),
                fight: fight::Fight::default(),
                editing: None,
                patches: Default::default(),
                replays: Default::default(),
                clipboard: Default::default(),
                copied: slint::Timer::default(),
                name: String::new(),
                audio,
                playing: None,
                games_begun: 0,
                capturing: None,
                reviewed: None,
                update,
                settled: None,
                key_held: Default::default(),
                key_action: None,
                grabbed: false,
                #[cfg(desktop)]
                discord: crate::discord::Client::new(),
                #[cfg(desktop)]
                presence: slint::Timer::default(),
                patch_clock: slint::Timer::default(),
                #[cfg(desktop)]
                began_at: None,
                welcome_name: String::new(),
                link_open: false,
                settings_held: Default::default(),
                about: Default::default(),
            })
        });
        wire(&app);
        #[cfg(target_arch = "wasm32")]
        {
            let (held, menu) = (Rc::downgrade(&app), Rc::downgrade(&app));
            crate::pad::install(
                move || with(&held, |app| app.push_input()),
                move || with(&menu, |app| app.open_menu()),
            );
        }
        {
            let mut app = app.borrow_mut();
            app.speak();
            app.nav.enter(Screen::Play, Control::Saves);
            if app.config.host.nickname.is_none() {
                app.welcome();
            }
            app.show();
            app.rescan();
            app.fetch_index();
            // (And every quarter hour, while the setting says to.)
            let me = app.me.clone();
            app.patch_clock
                .start(slint::TimerMode::Repeated, PATCH_CHECK_EVERY, move || {
                    with(&me, |app| app.fetch_index())
                });
            app.decode_logos();
            app.check_for_update();
            #[cfg(desktop)]
            {
                let me = app.me.clone();
                app.presence
                    .start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
                        with(&me, |app| app.presence())
                    });
            }
        }
        app
    }

    /// Set the UI in the language chosen: its strings, and the faces they
    /// are written in.
    fn speak(&mut self) {
        let script = i18n::script(&self.config.language);
        self.faces.prefer(script);
        let theme = self.ui.global::<Theme>();
        theme.set_body(fonts::family(script).into());
        theme.set_display(fonts::display(script).into());
        theme.set_display_bold(fonts::bold(script));
        theme.set_tracked(matches!(script, Script::Latin | Script::Cyrillic));
        let lang = self.config.language.clone();
        let tr = self.ui.global::<Tr>();
        tr.on_lookup(move |key, _| i18n::t(&lang, &key, &[]).into());
        tr.set_rev(tr.get_rev() + 1);
    }

    /// Run `work` off the window's thread, then `then` with what it came
    /// to.
    fn after<T: tango_platform::WasmNotSend + 'static>(
        &self,
        work: impl std::future::Future<Output = T> + tango_platform::WasmNotSend + 'static,
        then: impl FnOnce(&mut App, T) + 'static,
    ) {
        // (A page has no other threads: the work goes on in the page's
        // own loop.)
        #[cfg(target_arch = "wasm32")]
        self.after_here(work, then);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (me, work) = (self.me.clone(), tokio::spawn(work));
            let wait = async move {
                match work.await {
                    Ok(done) => with(&me, |app| then(app, done)),
                    Err(e) => log::error!("a piece of work failed: {e}"),
                }
            };
            if let Err(e) = slint::spawn_local(wait) {
                log::error!("nothing waits for a piece of work: {e}");
            }
        }
    }

    /// A wait on the window's own thread (a file dialog, which some
    /// systems want there), and what to do once it's over.
    fn after_here<T: 'static>(
        &self,
        work: impl std::future::Future<Output = T> + 'static,
        then: impl FnOnce(&mut App, T) + 'static,
    ) {
        let me = self.me.clone();
        let wait = async move {
            let done = work.await;
            with(&me, |app| then(app, done));
        };
        if let Err(e) = slint::spawn_local(wait) {
            log::error!("nothing waits for a dialog: {e}");
        }
    }

    // ---- The library ----

    fn rescan(&mut self) {
        if std::mem::replace(&mut self.scanning, true) {
            self.scan_again = true;
            return;
        }
        let work = library::scan(self.library.catalog.clone(), self.config.library.clone());
        self.after(work, |app, ()| {
            app.scanning = false;
            if std::mem::take(&mut app.scan_again) {
                app.rescan();
                return;
            }
            let first = !std::mem::replace(&mut app.scanned, true);
            if first {
                app.library.scanned_first(&app.config, &app.config.language);
            } else if app.editing.is_none() {
                // (What is being edited stays, until it is saved or not.)
                app.library.load(&app.config);
            }
            #[cfg(not(desktop))]
            if let Some((game, path)) = app.choose_when_scanned.take() {
                app.library
                    .selection
                    .pick_save(game, path, &app.library.catalog, &app.config.library);
                app.chosen();
            }
            app.fetch_missing_patch();
            app.show();
            app.resume_watch();
            if first && app.screen == Screen::Play && matches!(app.over, Over::Nothing) {
                app.focus_save();
            }
        });
    }

    /// Ask the repository what patches there are (not while a match is
    /// fought: a new list rescans the library).
    fn fetch_index(&mut self) {
        if !self.config.patch_updates || self.playing.is_some() {
            return;
        }
        let (url, folder) = (self.config.library.patch_repo_url(), self.config.library.patches_path());
        let work = async move {
            let http = crate::host::http();
            tango_library::patch::fetch_index(&http, &STORAGE, &url, &folder).await
        };
        self.after(work, |app, news| match news {
            Ok(true) => app.rescan(),
            Ok(false) => {}
            Err(e) => log::warn!("the list of patches wasn't fetched: {e}"),
        });
    }

    /// The games' logos, read off the window's thread and no larger than
    /// they are shown.
    fn decode_logos(&mut self) {
        let work = crate::host::blocking(|| {
            let mut out: Vec<(&'static str, u8, image::RgbaImage)> = vec![];
            for game in game::GAMES.iter() {
                let (family, variant) = game.family_and_variant();
                let seen = out.iter().any(|(f, v, _)| (*f, *v) == (family, variant));
                let Some(logo) = game.logo_image.filter(|_| !seen) else {
                    continue;
                };
                out.push((family, variant, logo.thumbnail(320, 320).to_rgba8()));
            }
            out
        });
        self.after(work, |app, logos| {
            app.logos.clear();
            for (family, variant, logo) in logos.unwrap_or_default() {
                let of = app.logos.entry(family).or_default();
                of.push((variant, build_view::picture(&logo)));
                of.sort_by_key(|(v, _)| *v);
            }
            app.show_games();
            app.show();
        });
    }

    /// A family's logos, at most the first two.
    fn logo_pair(&self, family: &str) -> (Image, Image) {
        let logos = self.logos.get(family).map(Vec::as_slice).unwrap_or_default();
        let logo = |at: usize| logos.get(at).map(|(_, l)| l.clone()).unwrap_or_default();
        (logo(0), logo(1))
    }

    /// Fetch the patch chosen, if it isn't here: choosing one is how it is
    /// got.
    /// The chosen patch's download: called off while it runs, tried again
    /// once it failed.
    fn patch_fetch(&mut self) {
        let Some(key) = self
            .library
            .selection
            .patch()
            .map(|(name, v)| (name.to_owned(), v.clone()))
        else {
            return;
        };
        match self.downloads.get(&key) {
            Some(download) if download.is_running() => {
                if let Some(stop) = self.patches.stops.get(&key) {
                    stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            Some(Download::Failed) => self.fetch_patch(key),
            _ => {}
        }
    }

    fn fetch_missing_patch(&mut self) {
        if let Some((key, _)) = self.library.missing_patch() {
            self.fetch_patch(key);
        }
    }

    /// The selection changed: it is remembered, read and shown; and in a
    /// lobby, the opponent told at once.
    fn chosen(&mut self) {
        self.library.selection.persist(&mut self.config.library);
        self.config.save(&STORAGE);
        self.fetch_missing_patch();
        self.library.load(&self.config);
        self.reconcile();
        self.ready_again();
        self.show();
        self.leave_failed();
    }

    /// The game, save and patch are being taken into a match: they don't
    /// change meanwhile.
    fn loadout_held(&self) -> bool {
        self.fight.state.terms_held()
    }

    // ---- What is shown ----

    fn show(&mut self) {
        self.ui.global::<Shell>().set_screen(self.screen);
        self.show_settings();
        self.show_about();
        self.show_patches();
        self.show_replays();
        self.show_saves();
        self.show_games();
        self.show_patch();
        self.show_save();
        self.show_lobby();
        self.show_edit();
        self.show_welcome();
        self.show_hints();
    }

    fn show_saves(&mut self) {
        let lang = &self.config.language;
        let view = self.ui.global::<PlayView>();
        let family = self.library.selection.family();
        // (Another game has other versions.)
        self.save_version = self
            .save_version
            .filter(|version| Some(version.family_and_variant().0) == family);
        let query = self.save_search.trim().to_lowercase();
        let mut saves = self.library.saves(&self.config);
        self.saves_total = saves.len();
        // (Where they are opened over the screen, all are there.)
        let version = self.save_version.filter(|_| self.saves_listed() && !self.in_lobby());
        saves.retain(|save| version.is_none_or(|version| save.game == version));
        saves.retain(|save| {
            let found = |text: String| text.to_lowercase().contains(&query);
            query.is_empty()
                || found(library::save_name(&self.config, &save.path))
                || found(self.version_name(save.game))
        });
        self.saves = saves;
        view.set_save_search(self.save_search.as_str().into());
        view.set_saves_total(self.saves_total as i32);
        let versions = family.map_or(0, |f| game::games_in_family(f).count());
        view.set_saves_version(match self.save_version {
            _ if versions < 2 => Default::default(),
            Some(version) => self.version_name(version).into(),
            None => t!(lang, "patches-filter-all").into(),
        });
        self.families = self.library.families(lang);
        let rows = self.saves.iter().map(|entry| SaveRow {
            name: library::save_name(&self.config, &entry.path).into(),
            version: self.version_name(entry.game).into(),
            owned: entry.owned,
            runs: self.library.selection.patch_supports(&self.library.catalog, entry.game),
        });
        view.set_saves(build_view::list(rows.collect()));
        let at = self
            .saves
            .iter()
            .position(|s| Some(s.path.as_path()) == self.library.selection.save());
        view.set_save(at.map_or(-1, |at| at as i32));
        let (short, full) = match family {
            Some(family) => names(lang, family),
            None => (t!(lang, "play-no-game"), String::new()),
        };
        view.set_game(short.into());
        view.set_game_full(full.into());
        let (logo, second_logo) = family.map(|f| self.logo_pair(f)).unwrap_or_default();
        view.set_game_logo(logo);
        view.set_game_second_logo(second_logo);
        let no_roms = self.scanned && self.library.catalog.roms.read().is_empty();
        view.set_state(if !self.scanned {
            PlayState::Scanning
        } else if no_roms {
            PlayState::NoRoms
        } else if self.library.model.is_none() {
            PlayState::NoSaves
        } else {
            PlayState::Ready
        });
        view.set_folder(self.missing_folder().display().to_string().into());
        view.set_can_create(!self.library.templates().is_empty());
        if matches!(self.over, Over::Pick(Pick::Save)) {
            let shell = self.ui.global::<Shell>();
            shell.set_pick_search(self.save_search.as_str().into());
            shell.set_pick_rows(build_view::list(self.save_rows()));
        }
    }

    /// The saves listed, to pick from.
    fn save_rows(&self) -> Vec<PickRow> {
        let chosen = self.library.selection.save();
        let row = |save: &library::SaveEntry| PickRow {
            text: library::save_name(&self.config, &save.path).into(),
            side: self.version_name(save.game).into(),
            on: Some(save.path.as_path()) == chosen,
            enabled: save.owned && self.library.selection.patch_supports(&self.library.catalog, save.game),
            ..Default::default()
        };
        self.saves.iter().map(row).collect()
    }

    /// Neither searched nor narrowed.
    fn list_all_saves(&mut self) {
        self.save_search.clear();
        self.save_version = None;
        self.show_saves();
    }

    /// The versions of the game, to list the saves of one, or of all.
    fn choose_save_version(&mut self) {
        let Some(family) = self.library.selection.family() else {
            return;
        };
        let versions: Vec<Option<GameRef>> = std::iter::once(None)
            .chain(game::games_in_family(family).map(Some))
            .collect();
        let rows = versions.iter().map(|version| PickRow {
            text: match version {
                Some(version) => self.version_name(*version).into(),
                None => t!(&self.config.language, "patches-filter-all").into(),
            },
            on: *version == self.save_version,
            enabled: true,
            ..Default::default()
        });
        let rows: Vec<PickRow> = rows.collect();
        let on = rows.iter().position(|r| r.on).unwrap_or(0);
        self.open_pick(Pick::SaveVersion(versions), rows, on);
    }

    fn search_saves(&mut self, text: String) {
        if self.save_search != text {
            self.save_search = text;
            self.show_saves();
        }
    }

    /// Which of its family's games one is. Nothing, for the only one.
    fn version_name(&self, game: GameRef) -> String {
        if game::games_in_family(game.family_and_variant().0).count() > 1 {
            game::variant_short_name(&self.config.language, game)
        } else {
            String::new()
        }
    }

    /// Where what is missing is looked for.
    fn missing_folder(&self) -> PathBuf {
        if self.library.catalog.roms.read().is_empty() {
            self.config.library.roms_path()
        } else {
            self.config.library.saves_path()
        }
    }

    fn show_games(&self) {
        let lang = &self.config.language;
        let chosen = self.library.selection.family();
        let tiles = self.families.iter().map(|entry| {
            let (logo, second_logo) = self.logo_pair(entry.family);
            GameTile {
                name: names(lang, entry.family).0.into(),
                note: saves_note(lang, entry).into(),
                logo,
                second_logo,
                owned: entry.owned,
                on: Some(entry.family) == chosen,
            }
        });
        let view = self.ui.global::<PlayView>();
        view.set_games(build_view::list(tiles.collect()));
        view.set_choosing(matches!(self.over, Over::Games));
    }

    /// Whether the save chosen can be played: its game is here, and its
    /// patch, if it has one.
    fn can_play(&self) -> bool {
        let Some(model) = &self.library.model else { return false };
        if !self.library.catalog.roms.read().contains_key(&model.game) {
            return false;
        }
        match self.library.selection.patch() {
            None => true,
            Some((name, version)) => self.library.catalog.patches.read().is_installed(name, version),
        }
    }

    fn show_patch(&self) {
        let lang = &self.config.language;
        let view = self.ui.global::<PlayView>();
        let selection = &self.library.selection;
        let none = || t!(lang, "play-no-patch");
        view.set_patch(selection.patch_name().map_or_else(none, str::to_string).into());
        view.set_can_patch(!self.library.patches(&self.config).is_empty());
        let version = selection.patch_version();
        let none = || t!(lang, "play-version-placeholder");
        view.set_patch_version(version.map_or_else(none, |v| v.to_string()).into());
        view.set_can_pick_version(!self.library.versions().is_empty());
        view.set_can_edit(self.can_edit());
        let key = selection.patch().map(|(name, v)| (name.to_owned(), v.clone()));
        let (note, fetch) = match key.and_then(|key| self.downloads.get(&key)) {
            Some(Download::Failed) => (t!(lang, "play-patch-download-failed"), 2),
            Some(running) if running.is_running() => match running.percent() {
                Some(percent) => (t!(lang, "play-patch-downloading-progress", percent = percent as i64), 1),
                None => (t!(lang, "play-patch-downloading"), 1),
            },
            _ => (String::new(), 0),
        };
        view.set_patch_note(note.into());
        view.set_patch_fetch(fetch);
    }

    /// The save chosen: who it is and what is in it.
    fn show_save(&mut self) {
        let lang = &self.config.language;
        let Some(model) = &self.library.model else {
            let build = self.ui.global::<Build>();
            build.set_data(build_view::nothing(lang));
            return;
        };
        let view = self.ui.global::<PlayView>();
        view.set_name(library::save_name(&self.config, &model.save_path).into());
        // (The family is named beside it.)
        view.set_version(self.version_name(model.game).into());
        let who = build_view::identity(lang, model);
        view.set_navi(who.name.into());
        view.set_emblem(who.emblem);
        let stats = who.stats.into_iter().map(|(label, value)| Stat {
            label: label.into(),
            value: value.into(),
        });
        view.set_stats(build_view::list(stats.collect()));
        self.show_build();
    }

    /// The save whose build shows: on the Replays screen, the player's
    /// chosen there; else the save chosen on Play.
    fn viewed(&self) -> Option<&tango_gamesupport_common_dataview::model::SaveModel> {
        match self.screen {
            Screen::Replays => self.replay_model(),
            Screen::Game => None,
            _ => self.library.model.as_ref(),
        }
    }

    fn show_build(&self) {
        // (A match's builds are over it.)
        if self.screen == Screen::Game {
            return;
        }
        let lang = &self.config.language;
        let build = self.ui.global::<tango_gamesupport_common_ui::Build>();
        let mut data = match self.viewed() {
            Some(model) => {
                let mut data = build_view::data(lang, model, self.tab_at(), self.grouped);
                // (Streamer mode: hidden until asked for, each build anew.)
                data.covered = self.config.host.streamer_mode && self.reviewed != self.build_key();
                // (The logo of the save's own version.)
                let (family, variant) = model.game.family_and_variant();
                let logos = self.logos.get(family).map(Vec::as_slice).unwrap_or_default();
                let cover = logos.iter().find(|(v, _)| *v == variant).or(logos.first());
                data.cover = cover.map(|(_, l)| l.clone()).unwrap_or_default();
                data
            }
            None => build_view::nothing(lang),
        };
        data.copied = build.get_data().copied;
        build.set_data(data);
    }

    /// What build shows, as streamer mode tells one from another: the
    /// save, or the replay and whose side of it.
    fn build_key(&self) -> Option<String> {
        match self.screen {
            Screen::Replays => {
                let path = self.replays_chosen()?;
                Some(format!("replay {} {}", path.display(), self.replays_side()))
            }
            _ => Some(format!("save {}", self.library.model.as_ref()?.save_path.display())),
        }
    }

    /// The build's tab shown, as a place among those this save has.
    fn tab_at(&self) -> usize {
        let Some(model) = self.viewed() else { return 0 };
        let tabs = build_view::tabs(model);
        tabs.iter().position(|t| Some(*t) == self.tab).unwrap_or(0)
    }

    fn show_tab(&mut self, at: usize) {
        let Some(model) = self.viewed() else { return };
        let tab = build_view::tabs(model).get(at).copied();
        self.tab = tab;
        self.show_build();
        self.show_hints();
    }

    fn show_hints(&self) {
        let lang = &self.config.language;
        let hint = |key: &str, pad: PadButton, text: String| Hint {
            key: key.into(),
            pad,
            text: text.into(),
            ..Default::default()
        };
        let enter = || hint("Enter", PadButton::South, t!(lang, "hint-choose"));
        let escape = |text: String| hint("Esc", PadButton::East, text);
        let mut hints = vec![hint("↑↓←→", PadButton::Move, t!(lang, "hint-move")), enter()];
        if self.nav.grabbed() {
            hints = vec![hint("←→", PadButton::Move, t!(lang, "hint-setting")), enter()];
        }
        if self.capturing.is_some() {
            hints = vec![hint("Esc", PadButton::Keyboard, t!(lang, "hint-cancel"))];
        }
        match self.over {
            _ if self.capturing.is_some() || self.nav.grabbed() => {}
            Over::Games | Over::Saves | Over::Pick(_) => hints.push(escape(t!(lang, "hint-close"))),
            // (Nothing stops an update that is going in.)
            Over::Ask(Ask::Update) if !self.update_asked() => hints.clear(),
            Over::Ask(_) => hints.push(escape(t!(lang, "hint-cancel"))),
            Over::Nothing if self.replays.render.open => hints.push(escape(t!(lang, "hint-close"))),
            Over::Nothing if self.screen == Screen::Play => {
                if !self.in_lobby() {
                    hints.push(hint("G", PadButton::North, t!(lang, "hint-game")));
                }
                if let Some(model) = &self.library.model {
                    if build_view::tabs(model).len() > 1 {
                        hints.push(Hint {
                            key2: "W".into(),
                            ..hint("Q", PadButton::Shoulders, t!(lang, "hint-tab"))
                        });
                    }
                    let command = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
                    hints.push(Hint {
                        key2: "C".into(),
                        ..hint(command, PadButton::West, t!(lang, "hint-copy"))
                    });
                }
                if self.in_lobby() {
                    hints.push(escape(t!(lang, "play-cancel")));
                }
            }
            Over::Nothing if self.screen == Screen::Game => {
                hints.push(escape(t!(lang, "session-resume")));
                if self.in_match() {
                    let key = self.setups_key().unwrap_or_default();
                    hints.push(Hint {
                        does: Control::MenuSetups,
                        ..hint(&key, PadButton::Keyboard, t!(lang, "input-key-setups"))
                    });
                }
            }
            Over::Nothing if self.screen == Screen::Edit => {
                hints = self.edit_hints();
            }
            Over::Nothing if self.screen == Screen::Welcome => {}
            Over::Nothing => hints.push(escape(t!(lang, "hint-back"))),
        }
        let shell = self.ui.global::<Shell>();
        shell.set_hints(build_view::list(hints));
        let note = match (&self.over, self.screen, self.scanned) {
            (Over::Nothing, Screen::Play, true) if !self.in_lobby() => {
                t!(lang, "play-saves-count", count = self.saves_total as i64)
            }
            _ => String::new(),
        };
        shell.set_note(note.into());
    }

    /// Put the focus where it belongs now, and what goes with it.
    fn settle(&mut self) {
        self.nav.settle(&self.ui, None);
        // (Since the last time: a key can have moved it before this.)
        let now = self.nav.focused().cloned();
        if std::mem::replace(&mut self.grabbed, self.nav.grabbed()) != self.nav.grabbed() {
            self.show_hints();
        }
        let moved = now != self.settled;
        self.settled = now;
        if self.screen == Screen::Edit {
            self.edit_focus_moved();
            self.show_detail();
            self.show_hints();
        }
        if !moved {
            return;
        }
        if self.screen == Screen::Settings {
            self.show_section();
            self.show_software_seen();
        }
        // (Away from the row that asks for a key, it asks no more.)
        if let (Some((cell, _)), Some(key), Over::Nothing) = (&self.capturing, &self.settled, &self.over) {
            if key.id != Control::SettingsBinding || key.index as usize != *cell {
                self.stop_capture();
            }
        }
        if matches!(self.over, Over::Games) {
            self.show_seen();
        }
    }

    /// The game the chooser's focus is on, in full.
    fn show_seen(&self) {
        let focused = self.nav.focused().filter(|key| key.id == Control::GamesTile);
        let chosen = || {
            let family = self.library.selection.family();
            self.families.iter().find(|f| Some(f.family) == family)
        };
        let entry = match focused {
            Some(key) => self.families.get(key.index as usize),
            None => chosen(),
        };
        let lang = &self.config.language;
        let view = self.ui.global::<PlayView>();
        view.set_seen(entry.map(|e| names(lang, e.family).1).unwrap_or_default().into());
        view.set_seen_note(entry.map(|e| saves_note(lang, e)).unwrap_or_default().into());
    }

    // ---- Keys and clicks ----

    /// A key, before the UI sees it. True if it was the app's.
    pub fn key(&mut self, event: &winit::event::KeyEvent) -> bool {
        use winit::keyboard::{Key as Pressed, NamedKey};
        if !event.state.is_pressed() {
            self.key_held.let_go(event.physical_key);
        }
        if self.capture_key(event) || self.game_key(event) {
            return true;
        }
        self.settings_key(event);
        if event.state != winit::event::ElementState::Pressed || self.composing {
            return false;
        }
        if self.nav.editing() {
            // (The field has the letters, Left and Right among them.)
            let Pressed::Named(named) = &event.logical_key else {
                return false;
            };
            match named {
                NamedKey::Escape => self.act(Action::Back),
                NamedKey::Enter => self.confirm_edit(),
                NamedKey::Tab | NamedKey::ArrowUp | NamedKey::ArrowDown => {
                    let did = self.nav.end_edit(true);
                    self.did(did);
                    if let Some(action) = input::key(event, self.modifiers, false) {
                        self.act(action);
                    }
                }
                _ => return false,
            }
            return true;
        }
        let Some(action) = input::key(event, self.modifiers, self.nav.on_field()) else {
            return false;
        };
        // (A move held repeats on the app's clock: `repeat_key`.)
        if action.repeats() {
            if event.repeat {
                return true;
            }
            self.key_held.start(event.physical_key, Instant::now());
            self.key_action = Some(action.clone());
        }
        self.used_keys(false);
        self.act(action);
        true
    }

    /// The move key held does what it did again, once it is time.
    fn repeat_key(&mut self) {
        if !self.in_front || self.nav.editing() {
            self.key_held.stop();
        } else if self.key_held.due(Instant::now()).is_some() {
            if let Some(action) = self.key_action.clone() {
                self.used_keys(false);
                self.act(action);
            }
        }
    }

    pub fn modifiers(&mut self, held: winit::keyboard::ModifiersState) {
        self.modifiers = held;
    }

    pub fn composing(&mut self, composing: bool) {
        self.composing = composing;
    }

    pub fn front(&mut self, in_front: bool) {
        self.in_front = in_front;
        self.game_front();
        // (Keys let go of in another app aren't seen let go.)
        self.settings_held.clear();
        if in_front && self.scanned && matches!(self.screen, Screen::Play | Screen::Welcome) {
            // (What changed in the folders while another app was used.)
            self.rescan();
        }
    }

    /// A phone's app goes to the background, where the system may end it
    /// without a word: what would be lost is written.
    #[cfg(phone)]
    pub fn background(&mut self, away: bool) {
        if let Some(playing) = &mut self.playing {
            playing.running.hold(away);
            if away {
                playing.running.flush_save();
            }
        }
        if away {
            crate::config::flush();
        }
    }

    /// The window's size changed (and the scale with it), or the UI scale.
    pub fn resized(&mut self) {
        let was = (self.on_phone(), self.in_panes());
        let listed = self.saves_listed();
        crate::fit(&self.ui, self.config.host.ui_scale);
        if (self.on_phone(), self.in_panes()) != was {
            self.nav.laid_out_anew();
        }
        if self.saves_listed() != listed {
            self.show_saves();
        }
        // (Turned on its side, a phone has the saves on the screen itself.)
        if matches!(self.over, Over::Saves) && self.saves_listed() {
            self.close();
        }
        // (And its editor both lists.)
        if self.screen == Screen::Edit {
            self.show_edit();
        }
        self.place_pictures();
        self.remember_window_size();
    }

    /// The window's size, kept for the next start unless it fills the
    /// screen (or is made to); and whether it is maximized.
    fn remember_window_size(&mut self) {
        use i_slint_backend_winit::WinitWindowAccessor;
        let seen = self.ui.window().with_winit_window(|window| {
            if window.fullscreen().is_some() {
                return None;
            }
            let size = window.inner_size().to_logical::<f32>(window.scale_factor());
            Some((window.is_maximized(), (size.width.round(), size.height.round())))
        });
        let Some(Some((maximized, size))) = seen else { return };
        let host = &mut self.config.host;
        if host.last_window_maximized != maximized {
            host.last_window_maximized = maximized;
            self.config.changed("last_window_maximized");
        }
        if !maximized && self.config.host.last_window_size != Some(size) {
            self.config.host.last_window_size = Some(size);
            self.config.changed("last_window_size");
        }
    }

    /// The window moved: while fullscreen, where (its screen's place), for
    /// the next start.
    pub fn moved(&mut self) {
        use i_slint_backend_winit::WinitWindowAccessor;
        let place = self.ui.window().with_winit_window(|window| {
            if window.fullscreen().is_none() {
                return None;
            }
            let at = window.outer_position().ok()?.to_logical::<f32>(window.scale_factor());
            Some((at.x, at.y))
        });
        let Some(Some(place)) = place else { return };
        if self.config.host.last_window_position != Some(place) {
            self.config.host.last_window_position = Some(place);
            self.config.changed("last_window_position");
        }
    }

    /// The window is up, with the size it was given: that's safe to give
    /// it again.
    #[cfg(desktop)]
    pub fn window_opened(&mut self) {
        self.config.host.window_geometry_unverified = false;
        self.config.changed("window_geometry_unverified");
        self.config.save(&crate::library::STORAGE);
    }

    /// A finger on the screen, over a game: whether it was the pad's.
    pub fn pad_touch(&mut self, touch: &winit::event::Touch) -> bool {
        #[cfg(phone)]
        {
            let said = crate::pad::touch(touch);
            match said {
                crate::pad::Said::Nothing => return false,
                crate::pad::Said::Held => self.push_input(),
                crate::pad::Said::Menu => self.open_menu(),
                crate::pad::Said::Same => {}
            }
            true
        }
        #[cfg(not(phone))]
        {
            let _ = touch;
            false
        }
    }

    pub fn pointer(&mut self) {
        self.nav.used_pointer();
        self.ui.global::<tango_ui::Nav>().set_shown(false);
        self.replay_pointer();
    }

    pub fn poll_pads(&mut self) {
        let (events, actions) = self.pads.poll(Instant::now(), self.in_front);
        if self.capture_pads(&events) || self.game_pads(&events) {
            self.key_held.stop();
            return;
        }
        self.repeat_key();
        self.settings_pads(&events);
        for action in actions {
            self.used_keys(true);
            self.act(action);
        }
    }

    fn used_keys(&mut self, pad: bool) {
        let other = self.nav.pad() != pad;
        self.nav.used_keys(pad);
        self.edit_keys_used();
        if other {
            self.show_hints();
        }
    }

    /// A step of a setting that was taken, or a click on one of its arrows:
    /// down or up.
    fn step(&mut self, id: Control, by: i32) {
        match id {
            Control::MenuDelay => self.step_menu_delay(by),
            Control::BarSpeed => self.step_speed(by),
            Control::SettingsVolume => self.step_volume(by as f32),
            _ if id.part() == Some(Part::Lobby) => {
                self.step_lobby(id, by);
            }
            _ => {}
        }
    }

    fn act(&mut self, action: Action) {
        if self.screen == Screen::Edit && matches!(self.over, Over::Nothing) && self.edit_act(&action) {
            self.settle();
            return;
        }
        let free = matches!(self.over, Over::Nothing) && self.screen == Screen::Play;
        // (The build's view shows on the Replays screen too.)
        let built = matches!(self.over, Over::Nothing) && matches!(self.screen, Screen::Play | Screen::Replays);
        let free_bar = self.on_bar() && matches!(self.over, Over::Nothing);
        match action {
            // (On a replay's bar, as over it.)
            Action::Go(dir @ (Direction::Up | Direction::Down)) if free_bar => {
                self.step_speed(if dir == Direction::Up { 1 } else { -1 })
            }
            Action::Go(dir @ (Direction::Up | Direction::Down)) if self.reading_software() => self.scroll_software(dir),
            Action::Go(dir) => {
                let did = self.nav.go(&self.ui, dir);
                self.did(did);
            }
            Action::Tab { back } => self.nav.tab(&self.ui, back),
            Action::Rows { by, page } => self.nav.rows(&self.ui, by, page),
            Action::Confirm => {
                self.nav.pressed(&self.ui);
                let did = self.nav.confirm(&self.ui);
                self.did(did);
            }
            Action::Back => self.back(),
            Action::Type(text) => self.nav.begin_edit(&self.ui, &text),
            // (The lobby takes the game's place.)
            Action::ChooseGame if free && !self.in_lobby() => self.choose_game(),
            Action::BuildTab(by) if built => self.step_tab(by),
            Action::Copy { image } if built => self.copy(image),
            Action::Menu if free && self.library.model.is_some() => self.save_menu(),
            Action::Menu if self.menu_open() && matches!(self.over, Over::Nothing) => self.close_menu(),
            Action::ChooseGame | Action::BuildTab(_) | Action::Copy { .. } | Action::Menu | Action::Edit(_) => {}
        }
        self.settle();
    }

    /// An action, as the save editor takes it. Whether it was the editor's.
    fn edit_act(&mut self, action: &Action) -> bool {
        use input::EditKey;
        match *action {
            Action::Go(dir) => self.edit_go(dir),
            Action::Back => self.edit_back(),
            Action::BuildTab(by) => {
                self.step_edit_page(by);
                true
            }
            Action::Edit(key) => {
                self.edit_key(key);
                true
            }
            // (A pad has no letters: its free buttons stand in.)
            Action::ChooseGame => {
                self.edit_key(EditKey::Regular);
                true
            }
            Action::Copy { .. } => {
                self.edit_key(EditKey::Remove);
                true
            }
            Action::Menu => {
                let held = self.nav.focused().is_some_and(|k| k.id == Control::Cell);
                self.edit_key(if held { EditKey::Compress } else { EditKey::Move });
                true
            }
            _ => false,
        }
    }

    fn step_tab(&mut self, by: i32) {
        let Some(model) = self.viewed() else { return };
        let count = build_view::tabs(model).len() as i32;
        if count > 1 {
            self.show_tab((self.tab_at() as i32 + by).rem_euclid(count) as usize);
        }
    }

    fn did(&mut self, did: Did) {
        match did {
            Did::Nothing => {}
            Did::Activate(key) => self.activate(&key),
            Did::Step(key, by) => self.step(key.id, by),
            Did::Edit { key, text, done } => {
                if key.id == Control::DialogField {
                    self.name = text;
                    self.show_question();
                } else if key.id.part() == Some(Part::Settings) {
                    self.edited_setting(key.id, text, done);
                } else if key.id == Control::WelcomeNickname {
                    self.edited_welcome(text, done);
                } else if key.id == Control::PatchesSearch {
                    self.search_patches(text);
                } else if matches!(key.id, Control::SavesSearch | Control::PickSearch) {
                    self.search_saves(text);
                } else if key.id == Control::ReplaysSearch {
                    self.search_replays(text);
                } else if matches!(key.id, Control::ProgramsSearch | Control::LibSearch) {
                    self.search_edit(text);
                } else if key.id == Control::EditName {
                    self.name_edited_save(text);
                } else if key.id == Control::LibUsed || key.id == Control::LibSecond {
                    // (What is typed counts once it is done.)
                    if done {
                        self.edit_typed(key.id, &text);
                    }
                } else if key.id == Control::Link {
                    self.fight.code = link_code(&text);
                    self.show_lobby();
                }
            }
        }
    }

    /// Esc, or a pad's B: what is open closes, or the screen goes back to
    /// Play.
    fn back(&mut self) {
        // (A setting that was taken is let go first.)
        if self.nav.grabbed() {
            self.nav.let_go();
            return;
        }
        if matches!(self.over, Over::Nothing) && self.about_back() {
            return;
        }
        // (The settings from a game go back to it, its menu as it was.)
        if self.screen == Screen::Settings && self.playing.is_some() && matches!(self.over, Over::Nothing) {
            self.back_to_game();
            return;
        }
        if self.menu_open() && matches!(self.over, Over::Nothing) {
            self.close_menu();
            return;
        }
        if self.on_bar() && matches!(self.over, Over::Nothing) {
            self.leave_bar();
            return;
        }
        if self.replays.render.open && matches!(self.over, Over::Nothing) {
            self.close_render();
            return;
        }
        if matches!(self.over, Over::Nothing) && self.close_detail() {
            return;
        }
        match self.over {
            Over::Nothing if matches!(self.screen, Screen::Game | Screen::Welcome) => {}
            Over::Nothing if self.screen == Screen::Play && self.in_lobby() => self.leave(),
            Over::Nothing if self.screen != Screen::Play => {
                self.go_to(Screen::Play);
                self.focus_save();
            }
            Over::Nothing => {}
            Over::Ask(Ask::Update) => self.skip_update(),
            _ => self.close(),
        }
    }

    fn close(&mut self) {
        let over = std::mem::replace(&mut self.over, Over::Nothing);
        // (The search was of what closes.)
        if matches!(over, Over::Saves | Over::Pick(Pick::Save)) {
            self.search_saves(String::new());
        }
        let part = match over {
            Over::Nothing => return,
            Over::Games => Part::Games,
            Over::Saves => Part::Saves,
            Over::Pick(_) => Part::Pick,
            Over::Ask(_) => Part::Dialog,
        };
        self.nav.close(part);
        let play = self.ui.global::<PlayView>();
        play.set_choosing(false);
        play.set_choosing_save(false);
        let shell = self.ui.global::<Shell>();
        shell.set_picking(false);
        shell.set_pick_searched(false);
        shell.set_pick_most(0);
        shell.set_asking(false);
        shell.set_ask_results(false);
        shell.set_ask_warnings(Default::default());
        shell.set_ask_progress(-1.0);
        self.show_hints();
    }

    fn go_to(&mut self, screen: Screen) {
        // (Not away from a game: its menu ends it.)
        if self.playing.is_some() && screen != Screen::Game {
            return;
        }
        self.close();
        if self.replays.render.open {
            self.close_render();
        }
        self.close_about();
        self.ui.global::<Shell>().set_detail(false);
        if self.screen == screen {
            // (Its tab chosen again: what it shows is read again.)
            match screen {
                Screen::Play | Screen::Patches => self.rescan(),
                Screen::Replays => self.rescan_replays(),
                _ => {}
            }
            return;
        }
        self.screen = screen;
        self.ui.global::<Shell>().set_screen(screen);
        // (The focus stays on the tab that was chosen. `back` moves it.)
        let (main, tab) = match screen {
            Screen::Play => (Control::Saves, 0),
            Screen::Replays => (Control::ReplaysList, 1),
            Screen::Patches => (Control::PatchesList, 2),
            Screen::Settings => (Control::Tab, 3),
            Screen::Game => (Control::MenuResume, 0),
            Screen::Edit => (Control::EditTab, 0),
            Screen::Welcome => (Control::WelcomeNickname, 0),
        };
        self.nav.enter(screen, main);
        self.nav.focus(Control::Tab, tab);
        if screen == Screen::Play {
            self.rescan();
        }
        if screen == Screen::Patches {
            self.rescan();
            self.show_patches();
        }
        if screen == Screen::Replays {
            self.rescan_replays();
            self.show_replays();
        }
        // (The build's view is the Replays screen's and Play's both.)
        self.show_build();
        self.show_hints();
    }

    fn activate(&mut self, key: &Key) {
        let at = key.index as usize;
        match key.id {
            Control::Tab if self.editing.is_some() => {}
            Control::Tab => self.go_to([Screen::Play, Screen::Replays, Screen::Patches, Screen::Settings][at.min(3)]),
            Control::Game => self.choose_game(),
            Control::GamesTile => self.pick_game(at),
            Control::DialogCancel if matches!(self.over, Over::Ask(Ask::Update)) => self.skip_update(),
            Control::GamesClose | Control::SavesClose | Control::PickClose | Control::DialogCancel => self.close(),
            Control::Back => self.back(),
            Control::SaveChoose => self.choose_save(),
            Control::Saves => {
                self.pick_save(at);
                if matches!(self.over, Over::Saves) {
                    self.close();
                }
            }
            Control::SavesVersion => self.choose_save_version(),
            Control::SavesNew => {
                self.close();
                self.new_save();
            }
            Control::SaveNew => self.new_save(),
            Control::SaveMenu => self.save_menu(),
            Control::Patch => self.pick_patch(),
            Control::PatchVersion => self.pick_version(),
            Control::PatchFetch => self.patch_fetch(),
            Control::PickRows => self.picked(at),
            Control::DialogConfirm => self.confirm(),
            Control::BuildTab => self.show_tab(at),
            Control::BuildGroup => {
                self.grouped = !self.grouped;
                self.show_tab(self.tab_at());
            }
            Control::BuildCopy => self.copy(false),
            Control::BuildCopyImage => self.copy(true),
            Control::BuildReview => {
                self.reviewed = self.build_key();
                self.show_build();
            }
            Control::Fight => self.start_fight(),
            Control::SaveEdit => self.edit_save(),
            Control::LobbyPage => self.ui.global::<LobbyView>().set_page(at as i32),
            Control::LinkSuggest => self.suggest_delay(),
            Control::SettingsResume => self.back_to_game(),
            Control::Exit => {
                let _ = slint::quit_event_loop();
            }
            #[cfg(desktop)]
            Control::MissingOpen => report("open the folder", crate::host::open_folder(&self.missing_folder())),
            // (A page has no folders, nor a phone: what is missing is picked
            // from the player's own.)
            #[cfg(not(desktop))]
            Control::MissingOpen => self.add_files(),
            id => match id.part() {
                Some(Part::Edit | Part::Programs | Part::Library) => self.activate_edit(id, at),
                Some(Part::Lobby) => self.activate_lobby(id),
                Some(Part::Patches) => self.activate_patches(id, at),
                Some(Part::Replays) => self.activate_replays(id, at),
                Some(Part::Render) => self.activate_render(id, at),
                Some(Part::Menu) => self.activate_menu(id),
                Some(Part::Bar) => self.activate_bar(id),
                Some(Part::Settings) => self.activate_setting(key),
                Some(Part::Welcome) => self.activate_welcome(id),
                // (Fields, and what only scrolls.)
                Some(Part::Top | Part::Play | Part::Saves | Part::Games | Part::Pick | Part::Dialog) | None => {}
            },
        }
    }

    /// Put the focus on the save chosen, in its list.
    fn focus_save(&mut self) {
        // (One that isn't listed is new, or has a new name.)
        if self.ui.global::<PlayView>().get_save() < 0 {
            self.list_all_saves();
        }
        let at = self.ui.global::<PlayView>().get_save().max(0);
        match self.saves_listed() && !self.in_lobby() {
            true => self.nav.focus(Control::Saves, at),
            false => self.nav.focus(Control::SaveChoose, 0),
        }
    }

    /// Put the focus on the replay chosen, in its list.
    fn focus_replay(&mut self) {
        let at = self.ui.global::<tango_window::ReplaysView>().get_selected().max(0);
        self.nav.focus(Control::ReplaysList, at);
    }

    // ---- Choosing ----

    fn choose_game(&mut self) {
        if self.loadout_held() {
            return;
        }
        let chosen = self.library.selection.family();
        let at = self.families.iter().position(|f| Some(f.family) == chosen).unwrap_or(0);
        self.over = Over::Games;
        self.nav.open(Part::Games, Key::new(Control::GamesTile, at as i32));
        self.show_games();
        self.show_seen();
        self.show_hints();
    }

    /// The saves over the screen, the one chosen marked: in a lobby, which
    /// has their list's place, under the button; on a phone, in a sheet.
    fn choose_save(&mut self) {
        if self.loadout_held() {
            return;
        }
        // (All of them, whatever was searched for last.)
        self.save_search.clear();
        self.show_saves();
        if self.in_lobby() && !self.upright() {
            let rows = self.save_rows();
            let on = rows.iter().position(|r| r.on).unwrap_or(0);
            let shell = self.ui.global::<Shell>();
            shell.set_pick_searched(true);
            shell.set_pick_search(Default::default());
            shell.set_pick_most(rows.len() as i32);
            self.open_pick(Pick::Save, rows, on);
            return;
        }
        let view = self.ui.global::<PlayView>();
        let at = view.get_save().max(0);
        self.over = Over::Saves;
        self.nav.open(Part::Saves, Key::new(Control::Saves, at));
        view.set_choosing_save(true);
        self.show_hints();
    }

    /// Whether the window has a phone's room, and its layout.
    fn on_phone(&self) -> bool {
        self.ui.global::<Theme>().get_phone()
    }

    /// Whether there is room for a list and, beside it, what is chosen in it.
    fn in_panes(&self) -> bool {
        self.ui.global::<Theme>().get_panes()
    }

    /// Whether Play has the list of saves on it, and not a button for them.
    fn saves_listed(&self) -> bool {
        self.ui.global::<PlayView>().get_saves_listed()
    }

    /// Something was chosen in the screen's list: with no room beside the
    /// list, it takes the list's place.
    fn show_chosen(&mut self) {
        if !self.in_panes() {
            self.ui.global::<Shell>().set_detail(true);
        }
    }

    /// The list again, if what is chosen in it has its place.
    fn close_detail(&mut self) -> bool {
        if self.in_panes() || !self.ui.global::<Shell>().get_detail() {
            return false;
        }
        match self.screen {
            Screen::Replays => self.focus_replay(),
            Screen::Patches => {
                let at = self.ui.global::<tango_window::PatchesView>().get_selected().max(0);
                self.nav.focus(Control::PatchesList, at);
            }
            _ => return false,
        }
        self.ui.global::<Shell>().set_detail(false);
        true
    }

    fn pick_game(&mut self, at: usize) {
        if self.loadout_held() {
            return;
        }
        let Some(entry) = self.families.get(at).filter(|f| f.owned) else {
            return;
        };
        let family = entry.family;
        self.close();
        self.save_search.clear();
        self.save_version = None;
        self.library
            .selection
            .pick_family(family, &self.library.catalog, &self.config.library);
        self.chosen();
        self.focus_save();
    }

    fn pick_save(&mut self, at: usize) {
        if self.loadout_held() {
            return;
        }
        let Some(entry) = self.saves.get(at).filter(|s| s.owned) else {
            return;
        };
        let (game, path) = (entry.game, entry.path.clone());
        self.library
            .selection
            .pick_save(game, path, &self.library.catalog, &self.config.library);
        self.chosen();
    }

    /// Open a list beside the control the focus is on, on row `on`.
    fn open_pick(&mut self, pick: Pick, rows: Vec<PickRow>, on: usize) {
        let anchor = self.nav.focused_rect().unwrap_or_default();
        self.open_pick_at(pick, rows, on, 0, anchor);
    }

    /// A list to pick from, under (or over) `anchor`, with a line over the
    /// row `divided` (none over the first).
    fn open_pick_at(&mut self, pick: Pick, rows: Vec<PickRow>, on: usize, divided: usize, anchor: Rect) {
        /// What is around the list in the window: the bar's height, the
        /// hints', and the room left to the window's edge.
        const TOP: f32 = 64.0;
        const BOTTOM: f32 = 44.0;
        const ROOM: f32 = 8.0;
        let window = self.ui.window();
        let size = window.size().to_logical(window.scale_factor());
        let width = anchor.w.max(340.0);
        let shell = self.ui.global::<Shell>();
        let divider = if divided > 0 { shell.get_pick_divider() } else { 0.0 };
        let search = match shell.get_pick_searched() {
            true => shell.get_pick_search_room(),
            false => 0.0,
        };
        let height = (rows.len() as f32 * 40.0 - 2.0 + divider + 12.0 + search).min(412.0);
        let below = anchor.bottom() + 6.0;
        let y = if below + height <= size.height - BOTTOM - ROOM {
            below
        } else {
            (anchor.y - 6.0 - height).max(TOP + ROOM)
        };
        // (From the control's left edge, or at the window's right side from
        // its right one.)
        let x = if anchor.x + width <= size.width - ROOM {
            anchor.x
        } else {
            anchor.x + anchor.w - width
        };
        shell.set_pick_x(x.max(ROOM));
        shell.set_pick_y(y);
        shell.set_pick_w(width);
        shell.set_pick_h(height);
        shell.set_pick_rows(build_view::list(rows));
        shell.set_pick_divided(divided as i32);
        shell.set_picking(true);
        self.open_over(pick, Key::new(Control::PickRows, on as i32));
    }

    /// What is picked from is over the screen: the focus goes to `main`,
    /// what is picked now.
    fn open_over(&mut self, pick: Pick, main: Key) {
        self.over = Over::Pick(pick);
        self.nav.open(Part::Pick, main);
        self.show_hints();
    }

    fn pick_patch(&mut self) {
        if self.loadout_held() {
            return;
        }
        let chosen = self.library.selection.patch_name().map(str::to_string);
        let patches = self.library.patches(&self.config);
        let mut rows = vec![PickRow {
            text: t!(&self.config.language, "play-no-patch").into(),
            on: chosen.is_none(),
            enabled: true,
            ..Default::default()
        }];
        rows.extend(patches.iter().map(|(name, here)| PickRow {
            text: name.into(),
            lead: match self.config.library.favorite_patches.contains(name) {
                true => Sign::Favorite,
                false => Sign::None,
            },
            sign: fetched(*here),
            on: chosen.as_ref() == Some(name),
            enabled: true,
            ..Default::default()
        }));
        let on = rows.iter().position(|r| r.on).unwrap_or(0);
        let values = std::iter::once(None)
            .chain(patches.into_iter().map(|(name, _)| Some(name)))
            .collect();
        self.open_pick(Pick::Patch(values), rows, on);
    }

    fn pick_version(&mut self) {
        if self.loadout_held() {
            return;
        }
        let chosen = self.library.selection.patch_version().cloned();
        let versions = self.library.versions();
        let rows: Vec<PickRow> = versions
            .iter()
            .map(|(version, here)| PickRow {
                text: version.to_string().into(),
                sign: fetched(*here),
                on: chosen.as_ref() == Some(version),
                enabled: true,
                ..Default::default()
            })
            .collect();
        let on = rows.iter().position(|r| r.on).unwrap_or(0);
        self.open_pick(Pick::Version(versions.into_iter().map(|(v, _)| v).collect()), rows, on);
    }

    fn save_menu(&mut self) {
        if self.loadout_held() {
            return;
        }
        let lang = &self.config.language;
        // (Nothing is played alone from a lobby.)
        let alone = [SaveAct::Training, SaveAct::Solo]
            .into_iter()
            .filter(|_| !self.in_lobby());
        let files = [
            SaveAct::OpenFolder,
            SaveAct::Duplicate,
            SaveAct::Rename,
            SaveAct::Delete,
        ];
        let acts: Vec<SaveAct> = alone.chain(files).collect();
        let rows = acts.iter().map(|act| PickRow {
            text: match act {
                SaveAct::Training => t!(lang, "play-training"),
                SaveAct::Solo => t!(lang, "play-solo"),
                SaveAct::OpenFolder => t!(lang, "save-open-folder"),
                SaveAct::Duplicate => t!(lang, "save-duplicate"),
                SaveAct::Rename => t!(lang, "save-rename"),
                SaveAct::Delete => t!(lang, "save-delete"),
            }
            .into(),
            enabled: !matches!(act, SaveAct::Training | SaveAct::Solo) || self.can_play(),
            ..Default::default()
        });
        let rows = rows.collect();
        self.nav.focus_now(&self.ui, Control::SaveMenu);
        let divided = acts.iter().position(|act| matches!(act, SaveAct::OpenFolder));
        let anchor = self.nav.focused_rect().unwrap_or_default();
        self.open_pick_at(Pick::SaveMenu(acts), rows, 0, divided.unwrap_or(0), anchor);
    }

    fn new_save(&mut self) {
        if self.loadout_held() {
            return;
        }
        let lang = &self.config.language;
        let templates = self.library.templates();
        let label = |(game, name): &(GameRef, String)| PickRow {
            text: template_name(lang, game, name).into(),
            side: game::variant_short_name(lang, game).into(),
            enabled: true,
            ..Default::default()
        };
        match templates.as_slice() {
            [] => {}
            [(game, template)] => {
                let (game, template) = (*game, template.clone());
                self.ask(Ask::New { game, template });
            }
            many => {
                let rows = many.iter().map(label).collect();
                self.open_pick(Pick::Template(templates), rows, 0);
            }
        }
    }

    fn picked(&mut self, at: usize) {
        // (By its place among those listed, which closing it changes.)
        if matches!(self.over, Over::Pick(Pick::Save)) {
            self.pick_save(at);
            self.close();
            return;
        }
        let Over::Pick(pick) = &self.over else { return };
        if matches!(
            pick,
            Pick::Language
                | Pick::DataFolder
                | Pick::DsStacking
                | Pick::DsPrimary
                | Pick::Relay
                | Pick::Theme
                | Pick::Accent
                | Pick::WindowSize
                | Pick::UiScale
                | Pick::VideoFilter
                | Pick::Binding(_)
        ) {
            let pick = pick.clone();
            self.close();
            self.picked_setting(&pick, at);
            return;
        }
        enum Then {
            Patch(Option<String>),
            SaveVersion(Option<GameRef>),
            Version(semver::Version),
            Menu(SaveAct),
            New(GameRef, String),
            OpponentView,
            PatchVersion(semver::Version),
            ReplayGame(Option<String>),
            ReplayWhen,
            RenderScale,
            Sort,
            Edit(tango_gamesupport_common_dataview::model::Edit),
        }
        let then = match pick {
            Pick::SaveVersion(versions) => versions.get(at).copied().map(Then::SaveVersion),
            Pick::Patch(names) => names.get(at).cloned().map(Then::Patch),
            Pick::Version(versions) => versions.get(at).cloned().map(Then::Version),
            Pick::SaveMenu(acts) => acts.get(at).copied().map(Then::Menu),
            Pick::Template(templates) => templates.get(at).cloned().map(|(g, t)| Then::New(g, t)),
            Pick::OpponentView => Some(Then::OpponentView),
            Pick::PatchVersion(versions) => versions.get(at).cloned().map(Then::PatchVersion),
            Pick::ReplayGame(families) => families.get(at).cloned().map(Then::ReplayGame),
            Pick::ReplayWhen => Some(Then::ReplayWhen),
            Pick::RenderScale => Some(Then::RenderScale),
            Pick::Edit(edits) => edits.get(at).cloned().map(Then::Edit),
            Pick::Sort => Some(Then::Sort),
            _ => None,
        };
        let Some(then) = then else { return };
        self.close();
        match then {
            Then::Patch(_) | Then::Version(_) | Then::New(..) if self.loadout_held() => {}
            Then::SaveVersion(version) => {
                self.save_version = version;
                self.show_saves();
            }
            Then::Patch(name) => {
                self.library
                    .selection
                    .pick_patch(name, &self.library.catalog, &self.config.library);
                self.chosen();
            }
            Then::Version(version) => {
                self.library.selection.pick_patch_version(version);
                self.chosen();
            }
            Then::New(game, template) => self.ask(Ask::New { game, template }),
            Then::OpponentView => self.pick_opponent_view(at),
            Then::PatchVersion(version) => self.pick_patch_version(version),
            Then::ReplayGame(family) => self.pick_replay_game(family),
            Then::ReplayWhen => self.pick_replay_when(at),
            Then::RenderScale => self.pick_render_scale(at),
            Then::Sort => self.picked_sort(at),
            Then::Edit(edit) => self.picked_edit(edit),
            Then::Menu(act) => match act {
                SaveAct::Training => self.play(Kind::Training),
                SaveAct::Solo => self.play(Kind::Solo),
                SaveAct::OpenFolder => {
                    if let Some(path) = self.library.selection.save() {
                        report("show the save's folder", crate::host::reveal(path));
                    }
                }
                SaveAct::Duplicate => self.ask(Ask::Duplicate),
                SaveAct::Rename => self.ask(Ask::Rename),
                SaveAct::Delete => self.ask(Ask::Delete),
            },
        }
    }

    // ---- Questions ----

    fn ask(&mut self, ask: Ask) {
        let lang = &self.config.language;
        let path = self.library.selection.save().map(Path::to_path_buf);
        let stem = path.as_deref().and_then(Path::file_stem);
        let stem = stem.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        self.name = match (&ask, &path) {
            (Ask::New { game, template }, _) => {
                let label = template_name(lang, game, template);
                let name = save::suggest_name(&game::display_name(lang, game), Some(&label));
                save::free_name(&STORAGE, &self.config.library.saves_path(), &name)
            }
            (Ask::Duplicate, Some(path)) => save::suggest_duplicate_stem(&STORAGE, path),
            (Ask::Rename | Ask::Delete, Some(_)) => stem,
            (Ask::Told | Ask::Results(_) | Ask::Discard | Ask::SaveAnyway | Ask::Update | Ask::Disconnect, _) => return,
            (_, None) => return,
        };
        let (title, confirm) = match &ask {
            Ask::New { .. } => (t!(lang, "save-new"), t!(lang, "save-new-confirm")),
            Ask::Duplicate => (t!(lang, "save-duplicate"), t!(lang, "save-duplicate")),
            Ask::Rename => (t!(lang, "save-rename"), t!(lang, "save-rename-confirm")),
            Ask::Delete => (
                t!(lang, "save-delete-prompt", name = self.name.clone()),
                t!(lang, "save-delete-confirm"),
            ),
            Ask::Told | Ask::Results(_) | Ask::Discard | Ask::SaveAnyway | Ask::Update | Ask::Disconnect => return,
        };
        let body = match &ask {
            Ask::New { game, template } => format!(
                "{} · {}",
                game::display_name(lang, game),
                template_name(lang, game, template)
            ),
            _ => String::new(),
        };
        let deletes = matches!(ask, Ask::Delete);
        let shell = self.ui.global::<Shell>();
        shell.set_ask_title(title.into());
        shell.set_ask_body(body.into());
        shell.set_ask_confirm(confirm.into());
        shell.set_ask_cancel(t!(lang, "save-action-cancel").into());
        shell.set_ask_danger(deletes);
        shell.set_ask_field(!deletes);
        shell.set_asking(true);
        self.over = Over::Ask(ask);
        if deletes {
            // (Enter pressed once too often cancels.)
            self.nav.open(Part::Dialog, Key::new(Control::DialogCancel, 0));
        } else {
            self.nav.open_editing(Part::Dialog, Key::new(Control::DialogField, 0));
        }
        self.show_question();
        self.show_hints();
    }

    /// The question's name as it is typed, and what is wrong with it.
    fn show_question(&self) {
        let Over::Ask(ask) = &self.over else { return };
        let problem = match ask {
            Ask::Delete
            | Ask::Told
            | Ask::Results(_)
            | Ask::Discard
            | Ask::SaveAnyway
            | Ask::Update
            | Ask::Disconnect => None,
            _ => save::validate_stem(self.name.trim()).err(),
        };
        let shell = self.ui.global::<Shell>();
        shell.set_ask_text(self.name.as_str().into());
        shell.set_ask_ready(problem.is_none());
        shell.set_ask_error(problem.map(|e| self.explain(&e)).unwrap_or_default().into());
    }

    fn explain(&self, error: &save::Error) -> String {
        let lang = &self.config.language;
        match error {
            save::Error::EmptyName => t!(lang, "save-error-empty"),
            save::Error::InvalidName => t!(lang, "save-error-invalid"),
            save::Error::Exists => t!(lang, "save-error-exists"),
            save::Error::NoParent | save::Error::Io(_) => t!(lang, "save-error-failed", error = error.to_string()),
        }
    }

    /// Enter in a field: what is typed is kept, and a question is answered
    /// with it.
    fn confirm_edit(&mut self) {
        let link = self.nav.focused().is_some_and(|k| k.id == Control::Link);
        let did = self.nav.end_edit(true);
        self.did(did);
        if link {
            self.start_fight();
        }
        self.confirm();
        self.settle();
    }

    fn confirm(&mut self) {
        let Over::Ask(ask) = &self.over else { return };
        if matches!(ask, Ask::Told) {
            self.close();
            return;
        }
        if matches!(ask, Ask::Discard) {
            self.discard_edit();
            return;
        }
        if matches!(ask, Ask::SaveAnyway) {
            self.close();
            self.write_edit();
            return;
        }
        if matches!(ask, Ask::Disconnect) {
            self.close();
            self.end_game();
            return;
        }
        if matches!(ask, Ask::Update) {
            self.install_update();
            return;
        }
        if let Ask::Results(replay) = ask {
            let replay = replay.clone();
            self.close();
            if let Some(path) = replay {
                self.go_to(Screen::Replays);
                self.watch(path);
            }
            return;
        }
        let path = self.library.selection.save().map(Path::to_path_buf);
        let name = self.name.trim().to_string();
        let gone = || save::Error::Io(std::io::ErrorKind::NotFound.into());
        let done = match ask {
            Ask::New { game, template } => {
                let (game, template) = (*game, template.clone());
                self.library.create(&self.config, game, &template, &name).map(|_| ())
            }
            Ask::Duplicate => path
                .ok_or_else(gone)
                .and_then(|path| save::duplicate(&STORAGE, &path, &name))
                .map(|path| self.library.selection.follow_save_file(path)),
            Ask::Rename => path
                .ok_or_else(gone)
                .and_then(|path| save::rename(&STORAGE, &path, &name))
                .map(|path| self.library.selection.follow_save_file(path)),
            Ask::Delete => path
                .ok_or_else(gone)
                .and_then(|path| save::delete(&STORAGE, &path))
                .map(|()| self.library.selection.clear_save()),
            Ask::Told | Ask::Results(_) | Ask::Discard | Ask::SaveAnyway | Ask::Update | Ask::Disconnect => Ok(()),
        };
        if let Err(e) = done {
            let shell = self.ui.global::<Shell>();
            shell.set_ask_error(self.explain(&e).into());
            if matches!(self.over, Over::Ask(Ask::Delete)) {
                // (That question has no field to say it under.)
                shell.set_ask_body(self.explain(&e).into());
            }
            return;
        }
        self.close();
        self.folder_changed();
    }

    /// The app changed the saves folder: it is read again, and the save
    /// chosen then shown.
    fn folder_changed(&mut self) {
        self.scanning = true;
        let work = library::scan(self.library.catalog.clone(), self.config.library.clone());
        self.after(work, |app, ()| {
            app.scanning = false;
            app.library
                .selection
                .pick_first_family_save(&app.library.catalog, &app.config.library);
            app.chosen();
            app.focus_save();
            app.settle();
        });
    }

    // ---- Copying ----

    /// Copy words: the link code, said copied on its button for a moment.
    fn copy_text(&mut self, text: String) {
        if let Err(e) = self.clipboard.text(&text) {
            log::error!("nothing was copied: {e}");
            return;
        }
        self.ui.global::<LobbyView>().set_copied(true);
        let ui = self.ui.as_weak();
        self.copied
            .start(slint::TimerMode::SingleShot, Duration::from_millis(1500), move || {
                if let Some(ui) = ui.upgrade() {
                    ui.global::<LobbyView>().set_copied(false);
                }
            });
    }

    /// Copy the build's tab shown, as text or as a picture.
    fn copy(&mut self, image: bool) {
        let at = self.tab_at();
        let Some(model) = self.viewed() else { return };
        if self.put_on_clipboard(model, at, image) {
            self.show_copied(if image { Copied::Image } else { Copied::Text });
        }
    }

    /// Tab `at` of `model`'s build, put on the clipboard as a picture or
    /// as text. Whether it was.
    fn put_on_clipboard(
        &self,
        model: &tango_gamesupport_common_dataview::model::SaveModel,
        at: usize,
        image: bool,
    ) -> bool {
        // (What is copied, made before the clipboard is reached.)
        let picture = match image {
            true => build_view::copied_image(model, at).map(Ok),
            false => build_view::copied_text(&self.config.language, model, at, self.grouped).map(Err),
        };
        let Some(picture) = picture else { return false };
        let done = match picture {
            Ok(picture) => self.clipboard.picture(picture.width(), picture.into_raw()),
            Err((text, Some(html))) => self.clipboard.rich_text(&text, &html),
            Err((text, None)) => self.clipboard.text(&text),
        };
        if let Err(e) = done {
            log::error!("nothing was copied: {e}");
            return false;
        }
        true
    }

    /// "Copied" on the button pressed, for a moment.
    fn show_copied(&mut self, copied: Copied) {
        let mark = |ui: &AppWindow, copied: Copied| {
            let build = ui.global::<Build>();
            let mut data = build.get_data();
            data.copied = copied;
            build.set_data(data);
        };
        mark(&self.ui, copied);
        let ui = self.ui.as_weak();
        self.copied
            .start(slint::TimerMode::SingleShot, Duration::from_millis(1500), move || {
                if let Some(ui) = ui.upgrade() {
                    mark(&ui, Copied::Nothing);
                }
            });
    }
}

/// A link code as it may be typed: lowercase letters, digits and dashes;
/// or, after a slash, a command to connect directly, as it is.
fn link_code(text: &str) -> String {
    if text.starts_with('/') {
        return text.chars().take(100).collect();
    }
    let kept = text.chars().filter(|c| c.is_alphanumeric() || *c == '-');
    kept.flat_map(char::to_lowercase).take(100).collect()
}

/// Run `f` on the app, unless it is gone, or in the middle of something:
/// then as soon as it isn't.
fn with(me: &Weak<RefCell<App>>, f: impl FnOnce(&mut App) + 'static) {
    let Some(app) = me.upgrade() else { return };
    let Ok(mut app) = app.try_borrow_mut() else {
        let me = me.clone();
        slint::Timer::single_shot(Duration::ZERO, move || with(&me, f));
        return;
    };
    f(&mut app);
}

/// A family's name, short (`BN6`) and in full.
fn names(lang: &unic_langid::LanguageIdentifier, family: &str) -> (String, String) {
    let full = game::family_display_name(lang, family);
    let short = game::family_str(family, lang, "short").unwrap_or_else(|| full.clone());
    (short, full)
}

fn saves_note(lang: &unic_langid::LanguageIdentifier, entry: &library::FamilyEntry) -> String {
    if entry.owned {
        t!(lang, "play-saves-count", count = entry.saves as i64)
    } else {
        t!(lang, "play-no-rom")
    }
}

/// A template's name: the game's word for it where it has one.
fn template_name(lang: &unic_langid::LanguageIdentifier, game: GameRef, template: &str) -> String {
    save::template_label(lang, game.family_and_variant().0, template).unwrap_or_else(|| {
        if template.is_empty() {
            t!(lang, "save-template-default")
        } else {
            template.to_string()
        }
    })
}

/// What marks a patch in a list to choose one from: that it is fetched
/// when it is chosen.
fn fetched(here: bool) -> Sign {
    match here {
        true => Sign::None,
        false => Sign::Download,
    }
}

/// An error, as it is logged.
fn in_words(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn report(what: &str, done: Result<(), String>) {
    if let Err(e) = done {
        log::error!("couldn't {what}: {e}");
    }
}

/// What the UI tells the app.
fn wire(app: &Rc<RefCell<App>>) {
    let ui = app.borrow().ui.clone_strong();
    let nav = ui.global::<tango_ui::Nav>();
    Tango::connect(&ui, app.borrow().nav.registry());

    let me = Rc::downgrade(app);
    nav.on_activate(move |id, index| {
        with(&me, move |app| {
            let did = app.nav.clicked(&app.ui, id, index);
            app.did(did);
            app.settle();
        })
    });
    let me = Rc::downgrade(app);
    nav.on_point(move |id, index| {
        with(&me, move |app| {
            let did = app.nav.pointed(id, index);
            app.did(did);
            app.settle();
        })
    });
    let me = Rc::downgrade(app);
    nav.on_step(move |id, _, by| {
        with(&me, move |app| {
            app.step(id, by);
            app.settle();
        })
    });
    let me = Rc::downgrade(app);
    nav.on_edit_began(move |_, _, text| {
        with(&me, move |app| {
            let did = app.nav.edit_began(&text);
            app.did(did);
        })
    });
    let me = Rc::downgrade(app);
    nav.on_edited(move |_, _, text| {
        with(&me, move |app| {
            let did = app.nav.edited(&text);
            app.did(did);
        })
    });
    let me = Rc::downgrade(app);
    nav.on_edit_done(move |_, _, _| with(&me, |app| app.confirm_edit()));
    let me = Rc::downgrade(app);
    nav.on_choose(move |id, index, value| {
        with(&me, move |app| match id {
            Control::SettingsVolume => app.set_volume(value as f32 / 100.0),
            Control::Drag => {
                app.pointer();
                app.navicust_pointer(index, value);
                app.settle();
            }
            Control::Color | Control::LibJump | Control::Remove => {
                app.pointer();
                app.edit_chose(id, index.max(0) as usize, value);
                app.settle();
            }
            _ => {}
        })
    });
    let me = Rc::downgrade(app);
    nav.on_hover(move |id, index, on| {
        with(&me, move |app| {
            if matches!(
                id,
                Control::Programs
                    | Control::Slot
                    | Control::Slots
                    | Control::Card
                    | Control::PlacesPlace
                    | Control::LibRows
                    | Control::LibNavis
            ) {
                app.edit_hovered(id, index, on);
            }
        })
    });
    let me = Rc::downgrade(app);
    let drag = ui.global::<tango_ui::Drag>();
    drag.on_moved(move |id, from, x, y| with(&me, move |app| app.row_over(id, from.max(0) as usize, (x, y))));
    let me = Rc::downgrade(app);
    drag.on_dropped(move |id, from, x, y| {
        with(&me, move |app| {
            app.pointer();
            app.row_dropped(id, from.max(0) as usize, (x, y));
            app.settle();
        })
    });
    let me = Rc::downgrade(app);
    drag.on_remove(move |id, index| {
        with(&me, move |app| {
            app.pointer();
            app.remove_row(id, index);
            app.settle();
        })
    });
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Game>()
        .on_pointer(move |kind, x, y| with(&me, move |app| app.game_pointer(kind, x, y)));
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Game>()
        .on_scrub(move |kind, at| with(&me, move |app| app.scrub(kind, at)));
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Game>()
        .on_warning(move |kind| with(&me, move |app| app.warning(kind)));
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Game>()
        .on_link_toggle(move || with(&me, move |app| app.toggle_link()));
    // (A README's links, and the credits', go to the web and nowhere else.)
    let follow = |url: slint::SharedString| {
        if url.starts_with("https://") || url.starts_with("http://") {
            report("open a link", crate::host::open_url(url.as_str()));
        }
    };
    ui.global::<tango_window::PatchesView>().on_link(follow);
    ui.global::<tango_window::AboutView>().on_link(follow);
    let me = Rc::downgrade(app);
    ui.global::<tango_window::ReplaysView>()
        .on_chart_hover(move |at, x| with(&me, move |app| app.chart_hover(at, x)));
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Game>().on_open_menu(move || {
        with(&me, move |app| {
            if !app.menu_open() {
                app.open_menu();
            }
        })
    });
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Game>()
        .on_bar_hover(move |on| with(&me, move |app| app.bar_hovered(on)));
    let me = Rc::downgrade(app);
    ui.global::<tango_window::Setups>()
        .on_close(move || with(&me, move |app| app.keep_setups(false)));
    nav.set_ready(true);
}
