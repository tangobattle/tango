//! Files brought into a page or a phone's app: they have no folders to drop
//! them in, so they are picked from the player's own and filed where a desktop's
//! would be.
//!
//! What a file is was never told by its name: a ROM is known by its
//! header, a save by the game that reads it, a replay by decoding it. So
//! the picker asks for anything (a phone's picker greys out names it has
//! no type for, which is every one of these), and each file is filed by
//! what it turns out to be.

use super::App;
use crate::t;
use std::path::{Path, PathBuf};
use tango_library::storage::{self, Storage};
use tango_library::{game, save};

/// What a file turned out to be.
enum Filed {
    Rom,
    /// A save, of this game, kept here.
    Save(tango_library::rom::GameRef, PathBuf),
    Replay,
    /// Nothing this build knows.
    Unknown,
}

impl App {
    /// Pick files and file them, then say how it went.
    pub(super) fn add_files(&mut self) {
        let library = self.config.library.clone();
        self.after_here(crate::host::pick_files(), move |app, picked| {
            let picked = match picked {
                Ok(picked) if picked.is_empty() => return,
                Ok(picked) => picked,
                Err(e) => {
                    log::error!("no files were picked: {e}");
                    return;
                }
            };
            let filed: Vec<Filed> = picked
                .into_iter()
                .map(|file| file_one(&library, &file.name, file.bytes))
                .collect();
            let count = |which: fn(&Filed) -> bool| filed.iter().filter(|f| which(f)).count() as i64;
            let roms = count(|f| matches!(f, Filed::Rom));
            let saves = count(|f| matches!(f, Filed::Save(..)));
            let replays = count(|f| matches!(f, Filed::Replay));
            let unknown = count(|f| matches!(f, Filed::Unknown));
            // (The last save that came in is the one chosen, once read.)
            if let Some(Filed::Save(game, path)) = filed.iter().rev().find(|f| matches!(f, Filed::Save(..))) {
                app.choose_when_scanned = Some((game, path.clone()));
            }
            if roms + saves > 0 {
                app.rescan();
            }
            if replays > 0 {
                app.rescan_replays();
            }
            let lang = &app.config.language;
            let mut body = t!(lang, "files-added", roms = roms, saves = saves, replays = replays);
            if unknown > 0 {
                body.push_str("\n\n");
                body.push_str(&t!(lang, "files-unknown", count = unknown));
            }
            app.tell(t!(lang, "settings-files"), body);
        });
    }
}

/// File one picked file by what it is.
fn file_one(library: &tango_library::config::Config, name: &str, mut bytes: Vec<u8>) -> Filed {
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
    let (path, filed) = if let Some(game) = game::detect(&mut bytes) {
        // (Detection grows a trimmed dump back to the whole image: that
        // is what is kept. One file a game, whatever it was called.)
        let (family, variant) = game.family_and_variant();
        let extension = extension.unwrap_or_else(|| "rom".to_string());
        (
            library.roms_path().join(format!("{family}-{variant}.{extension}")),
            Filed::Rom,
        )
    } else if let Some(game) = save::detect_game(&bytes) {
        // (Named as the player named it; one of the same name already
        // here isn't written over.)
        match spot(&library.saves_path(), &stem, "sav", &bytes) {
            Spot::Free(path) => (path.clone(), Filed::Save(game, path)),
            Spot::Same(path) => return Filed::Save(game, path),
        }
    } else if tango_replay::Replay::decode(std::io::Cursor::new(&bytes)).is_ok() {
        match spot(&library.replays_path(), &stem, tango_replay::EXTENSION, &bytes) {
            Spot::Free(path) => (path, Filed::Replay),
            Spot::Same(_) => return Filed::Replay,
        }
    } else {
        log::warn!("{name}: not a ROM, a save or a replay");
        return Filed::Unknown;
    };
    match crate::library::STORAGE.write(&path, &bytes) {
        Ok(()) => filed,
        Err(e) => {
            log::error!("{name} wasn't kept: {e}");
            Filed::Unknown
        }
    }
}

/// Where a file goes in its folder.
enum Spot {
    /// Here, where nothing is.
    Free(PathBuf),
    /// Nowhere: it is here already.
    Same(PathBuf),
}

/// Where in `folder` a file named `stem` goes: its own name, or with a
/// number after it if that is taken by another file.
fn spot(folder: &Path, stem: &str, extension: &str, bytes: &[u8]) -> Spot {
    let mut n = 1;
    loop {
        let name = match n {
            1 => format!("{stem}.{extension}"),
            n => format!("{stem} ({n}).{extension}"),
        };
        let path = folder.join(name);
        match storage::read_opt(&crate::library::STORAGE, &path) {
            Ok(Some(there)) if there == bytes => return Spot::Same(path),
            Ok(Some(_)) => n += 1,
            _ => return Spot::Free(path),
        }
    }
}
