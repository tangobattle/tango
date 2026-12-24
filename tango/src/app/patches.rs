//! The Patches screen: the list of every patch there is, the one chosen,
//! and fetching, removing and starring them.

use super::{report, with, App, Pick};
use crate::library::{self, Fetching, STORAGE};
use crate::t;
use slint::ComponentHandle;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tango_library::patch::{self, Download, VersionKey};
use tango_ui::{Control, FactLine, PickRow, Sign};
use tango_window::{PatchRow, PatchesView};

/// Which patches the list shows.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Filter {
    #[default]
    All,
    Here,
    ToGet,
}

#[derive(Default)]
pub(super) struct Patches {
    filter: Filter,
    search: String,
    /// The names listed, in the list's order.
    names: Vec<String>,
    chosen: Option<String>,
    version: Option<semver::Version>,
    /// READMEs fetched for versions not here (`None`: there is none).
    readmes: HashMap<VersionKey, Option<String>>,
    refreshing: bool,
    refresh_failed: Option<String>,
    /// What stops each download under way.
    pub(super) stops: HashMap<VersionKey, Arc<AtomicBool>>,
}

impl App {
    pub(super) fn show_patches(&mut self) {
        let lang = &self.config.language;
        let catalog = self.library.catalog.patches.read();
        let view = self.ui.global::<PatchesView>();
        let state = &mut self.patches;
        let favorites = &self.config.library.favorite_patches;
        let query = state.search.trim().to_lowercase();
        let mut names: Vec<String> = catalog
            .names()
            .into_iter()
            .filter(|name| {
                let here = catalog.installed.contains_key(*name);
                match state.filter {
                    Filter::All => true,
                    Filter::Here => here,
                    Filter::ToGet => !here,
                }
            })
            .filter(|name| {
                query.is_empty()
                    || name.to_lowercase().contains(&query)
                    || catalog.title(name).is_some_and(|t| t.to_lowercase().contains(&query))
            })
            .map(str::to_string)
            .collect();
        // (Favorites first, and else by name.)
        names.sort_by(|a, b| favorites.contains(b).cmp(&favorites.contains(a)).then_with(|| a.cmp(b)));
        let rows =
            names
                .iter()
                .map(|name| {
                    let fetching = catalog.versions(name).keys().find_map(|v| {
                        match self.downloads.get(&(name.clone(), v.clone())) {
                            Some(Download::Running(p)) => Some(fetch_note(lang, p)),
                            _ => None,
                        }
                    });
                    PatchRow {
                        title: catalog.title(name).unwrap_or(name).into(),
                        sign: match fetching.is_none() && catalog.installed.contains_key(name) {
                            true => Sign::Done,
                            false => Sign::Download,
                        },
                        side: fetching.unwrap_or_default().into(),
                        favorite: favorites.contains(name),
                    }
                })
                .collect();
        view.set_rows(crate::build_view::list(rows));
        view.set_selected(
            state
                .chosen
                .as_ref()
                .and_then(|c| names.iter().position(|n| n == c))
                .map_or(-1, |at| at as i32),
        );
        view.set_filter(match state.filter {
            Filter::All => 0,
            Filter::Here => 1,
            Filter::ToGet => 2,
        });
        view.set_search(state.search.as_str().into());
        let note = match (&state.refresh_failed, state.refreshing, self.scanned) {
            (_, true, _) => t!(lang, "patches-refreshing"),
            (Some(e), false, _) => t!(lang, "patches-refresh-failed", error = e.clone()),
            (None, false, false) => t!(lang, "patches-scanning"),
            _ => String::new(),
        };
        view.set_note(note.into());
        state.names = names;

        // The patch chosen.
        let Some(name) = state.chosen.clone().filter(|n| catalog.names().contains(n.as_str())) else {
            view.set_shown(false);
            return;
        };
        let versions = catalog.versions(&name);
        if !state.version.as_ref().is_some_and(|v| versions.contains_key(v)) {
            state.version = versions.keys().next_back().cloned();
        }
        let Some(version) = state.version.clone() else {
            view.set_shown(false);
            return;
        };
        let info = &versions[&version];
        let installed = catalog.installed.get(&name);
        let indexed = catalog.index.latest(&name).map(|(_, e)| e);
        let authors = installed
            .map(|p| p.authors.clone())
            .or_else(|| indexed.map(|e| e.authors.clone()))
            .unwrap_or_default();
        let license = installed
            .and_then(|p| p.license.clone())
            .or_else(|| indexed.and_then(|e| e.license.clone()));
        let source = installed
            .and_then(|p| p.source.clone())
            .or_else(|| indexed.and_then(|e| e.source.clone()));
        let mut games: Vec<String> = catalog
            .supported_games(&name, &version)
            .into_iter()
            .map(|g| tango_library::game::display_name(lang, g))
            .collect();
        games.sort();
        let mut facts = vec![];
        let mut fact = |label: String, value: String| {
            if !value.is_empty() {
                facts.push(FactLine {
                    label: label.trim_end_matches(':').to_uppercase().into(),
                    value: value.into(),
                })
            }
        };
        fact(
            t!(lang, "patches-details-authors"),
            patch::display_authors(&authors).join(", "),
        );
        fact(t!(lang, "patches-details-license"), license.unwrap_or_default());
        fact(t!(lang, "patches-details-source"), source.unwrap_or_default());
        fact(t!(lang, "patches-details-games"), games.join("\n"));
        let netplay = info.netplay().map(|c| match c {
            tango_patch::Compatibility::Isolated => t!(lang, "patches-netplay-isolated"),
            tango_patch::Compatibility::Vanilla => t!(lang, "patches-netplay-vanilla"),
            tango_patch::Compatibility::Group(group) => t!(lang, "patches-netplay-group", group = group.clone()),
        });
        fact(t!(lang, "patches-netplay-compatibility"), netplay.unwrap_or_default());
        let key = (name.clone(), version.clone());
        let readme = match info.installed {
            Some(v) => v.readme.clone(),
            None => state.readmes.get(&key).cloned().flatten(),
        };
        let fetching = match self.downloads.get(&key) {
            Some(Download::Running(p)) => fetch_note(lang, p),
            _ => String::new(),
        };
        let mut version_text = version.to_string();
        if let Some(size) = info.size().filter(|_| !info.is_installed()) {
            version_text = format!("{version_text}  ·  {}", in_size(size));
        }
        view.set_shown(true);
        view.set_title(catalog.title(&name).unwrap_or(&name).into());
        view.set_name(name.as_str().into());
        view.set_favorite(favorites.contains(&name));
        view.set_facts(crate::build_view::list(facts));
        view.set_version(version_text.into());
        view.set_installed(info.is_installed());
        view.set_available(info.indexed.is_some());
        view.set_fetching(fetching.into());
        view.set_failed(matches!(self.downloads.get(&key), Some(Download::Failed)));
        view.set_has_readme(readme.as_ref().is_some_and(|r| !r.trim().is_empty()));
        view.set_readme(
            readme
                .as_deref()
                .map(crate::markdown::styled)
                .unwrap_or_else(|| slint::StyledText::from_plain_text("")),
        );
        let want_readme = !info.is_installed()
            && !state.readmes.contains_key(&key)
            && info.indexed.is_some_and(|e| e.readme.is_some());
        drop(catalog);
        if want_readme {
            self.fetch_readme(key);
        }
    }

    /// A control of the screen.
    pub(super) fn activate_patches(&mut self, id: Control, at: usize) {
        match id {
            Control::PatchesList => {
                self.patches.chosen = self.patches.names.get(at).cloned();
                self.patches.version = None;
                self.show_chosen();
            }
            Control::PatchesFilter => {
                self.patches.filter = [Filter::All, Filter::Here, Filter::ToGet][at.min(2)];
            }
            Control::PatchesRefresh => self.refresh_index(),
            Control::PatchesFavorite => {
                let Some(name) = self.patches.chosen.clone() else {
                    return;
                };
                let favorites = &mut self.config.library.favorite_patches;
                if !favorites.remove(&name) {
                    favorites.insert(name);
                }
                self.config.save(&STORAGE);
            }
            Control::PatchesVersion => {
                let Some(name) = self.patches.chosen.clone() else {
                    return;
                };
                let catalog = self.library.catalog.patches.read();
                let versions: Vec<semver::Version> = catalog.versions(&name).into_keys().rev().collect();
                let rows = versions
                    .iter()
                    .map(|v| PickRow {
                        text: v.to_string().into(),
                        sign: match catalog.is_installed(&name, v) {
                            true => Sign::Done,
                            false => Sign::Download,
                        },
                        on: self.patches.version.as_ref() == Some(v),
                        enabled: true,
                        ..Default::default()
                    })
                    .collect();
                drop(catalog);
                let on = versions
                    .iter()
                    .position(|v| self.patches.version.as_ref() == Some(v))
                    .unwrap_or(0);
                self.open_pick(Pick::PatchVersion(versions), rows, on);
                return;
            }
            Control::PatchesAction => {
                let Some(key) = self.chosen_version() else { return };
                let installed = self.library.catalog.patches.read().is_installed(&key.0, &key.1);
                if let Some(stop) = self.patches.stops.get(&key) {
                    stop.store(true, Ordering::Relaxed);
                } else if installed {
                    let patches = self.config.library.patches_path();
                    report(
                        "remove the patch",
                        patch::uninstall(&STORAGE, &patches, &key.0, &key.1).map_err(super::in_words),
                    );
                    self.library.read_again();
                    self.rescan();
                } else {
                    self.fetch_patch(key);
                }
            }
            Control::PatchesReveal => {
                let Some((name, version)) = self.chosen_version() else {
                    return;
                };
                let path = patch::package_path(&self.config.library.patches_path(), &name, &version);
                report("show the package", crate::host::reveal(&path));
            }
            _ => return,
        }
        self.show_patches();
    }

    /// A version picked from the screen's list.
    pub(super) fn pick_patch_version(&mut self, version: semver::Version) {
        self.patches.version = Some(version);
        self.show_patches();
    }

    pub(super) fn search_patches(&mut self, text: String) {
        self.patches.search = text;
        self.show_patches();
    }

    fn chosen_version(&self) -> Option<VersionKey> {
        Some((self.patches.chosen.clone()?, self.patches.version.clone()?))
    }

    /// Ask the repository again what there is.
    pub(super) fn refresh_index(&mut self) {
        if std::mem::replace(&mut self.patches.refreshing, true) {
            return;
        }
        self.patches.refresh_failed = None;
        let url = self.config.library.patch_repo_url();
        let folder = self.config.library.patches_path();
        let work = async move {
            let http = crate::host::http();
            patch::fetch_index(&http, &STORAGE, &url, &folder)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string())
        };
        self.after(work, |app, done| {
            app.patches.refreshing = false;
            app.patches.refresh_failed = done.err();
            app.rescan();
            app.show_patches();
        });
    }

    fn fetch_readme(&mut self, key: VersionKey) {
        let url = self.config.library.patch_repo_url();
        let path = {
            let catalog = self.library.catalog.patches.read();
            catalog.entry(&key.0, &key.1).and_then(|e| e.readme.clone())
        };
        let Some(path) = path else { return };
        // (Asked for once: an answer, or none, is kept.)
        self.patches.readmes.insert(key.clone(), None);
        let work = async move {
            use tango_library::http::{Fetch, Http, Request};
            let url = format!("{}/{path}", url.trim_end_matches('/'));
            let request = Request {
                url: &url,
                if_none_match: None,
                // (A README is text: no more than a megabyte of it.)
                max_len: Some(1 << 20),
                on_progress: None,
            };
            match crate::host::http().get(request).await {
                // (An empty one is none.)
                Ok(Fetch::Body { body, .. }) if !body.is_empty() => Some(String::from_utf8_lossy(&body).into_owned()),
                Ok(_) => None,
                Err(e) => {
                    log::warn!("the README wasn't fetched: {e}");
                    None
                }
            }
        };
        self.after(work, move |app, readme| {
            app.patches.readmes.insert(key, readme);
            app.show_patches();
        });
    }

    /// Fetch a patch's version, unless it is being fetched.
    pub(super) fn fetch_patch(&mut self, key: VersionKey) {
        if self.downloads.get(&key).is_some_and(|d| d.is_running()) {
            return;
        }
        let entry = {
            let catalog = self.library.catalog.patches.read();
            catalog.entry(&key.0, &key.1).cloned()
        };
        let Some(entry) = entry else { return };
        let none = patch::Progress {
            downloaded: 0,
            total: 0,
        };
        self.downloads.insert(key.clone(), Download::Running(none));
        let stop = Arc::new(AtomicBool::new(false));
        self.patches.stops.insert(key.clone(), stop.clone());
        let (tell, mut news) = tokio::sync::mpsc::unbounded_channel();
        tango_platform::spawn(library::fetch_patch(
            self.config.library.patch_repo_url(),
            self.config.library.patches_path(),
            key.clone(),
            entry,
            tell,
            stop,
        ));
        let me = self.me.clone();
        let listen = async move {
            while let Some(news) = news.recv().await {
                let key = key.clone();
                with(&me, move |app| app.fetching(&key, news));
            }
        };
        if let Err(e) = slint::spawn_local(listen) {
            log::error!("nothing follows the download: {e}");
        }
    }

    pub(super) fn fetching(&mut self, key: &VersionKey, news: Fetching) {
        match news {
            Fetching::Progress(progress) => {
                self.downloads.insert(key.clone(), Download::Running(progress));
            }
            Fetching::Done(Ok(installed)) => {
                self.downloads.remove(key);
                self.patches.stops.remove(key);
                if installed {
                    // (Without it the save was read from the game as it is.)
                    self.library.read_again();
                    // (A scan under way may have passed the file by.)
                    self.scanning = false;
                    self.rescan();
                }
            }
            Fetching::Done(Err(e)) => {
                log::warn!("{} {} wasn't fetched: {e}", key.0, key.1);
                self.patches.stops.remove(key);
                self.downloads.insert(key.clone(), Download::Failed);
            }
        }
        self.show_patch();
        self.show_patches();
    }
}

fn fetch_note(lang: &unic_langid::LanguageIdentifier, progress: &patch::Progress) -> String {
    match Download::Running(*progress).percent() {
        Some(percent) => t!(lang, "patches-downloading-progress", percent = percent as i64),
        None => t!(lang, "patches-downloading"),
    }
}

/// A size in bytes, as people say it.
fn in_size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} B"),
        1_000..1_000_000 => format!("{:.0} KB", bytes as f64 / 1e3),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    }
}

/// A README's Markdown as plain text: links their words, emphasis gone,
/// headings and lists as they read.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_people_say_them() {
        assert_eq!(in_size(512), "512 B");
        assert_eq!(in_size(48_000), "48 KB");
        assert_eq!(in_size(2_500_000), "2.5 MB");
    }
}
