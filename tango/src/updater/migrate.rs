//! Coming from a Tango that predates Velopack (5.1.51 and older).
//!
//! Its updater downloaded the new version's installer to
//! `<data>/updater`. On Windows it then ran it; on the other platforms it
//! only opened it, and left the rest to the player.

use std::path::{Path, PathBuf};

/// Delete what the old updater downloaded.
pub fn remove_old_downloads(data_path: &Path) {
    let dir = data_path.join("updater");
    // An AppImage can be started right where it was downloaded to, and then
    // this is the only copy.
    if std::env::var_os("APPIMAGE").is_some_and(|app| Path::new(&app).starts_with(&dir)) {
        return;
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Started from the disk image the old updater opened, take the place of the
/// old copy in Applications and start over from there.
///
/// Only a copy that can't update itself is replaced: from then on, opening a
/// disk image does nothing special, like for someone who has no Tango yet.
#[cfg(target_os = "macos")]
pub fn replace_old_copy() {
    let Some((bundle, volume)) = disk_image() else {
        return;
    };
    let Some(old) = old_copy(&bundle) else {
        return;
    };
    if let Err(e) = replace_bundle(&bundle, &old) {
        // It still runs fine from here, and can be dragged over as ever.
        eprintln!("could not replace {}: {e:#}", old.display());
        return;
    }

    // Both have to wait for this process: it keeps the disk image busy.
    const RELAUNCH: &str = r#"
        pid=$1 app=$2 volume=$3; shift 3
        for _ in $(seq 100); do kill -0 "$pid" 2>/dev/null || break; sleep 0.1; done
        open -n "$app" --args "$@"
        hdiutil detach "$volume"
    "#;
    let relaunch = std::process::Command::new("/bin/sh")
        .args(["-c", RELAUNCH, "sh"])
        .arg(std::process::id().to_string())
        .args([&old, &volume])
        .args(std::env::args_os().skip(1))
        .current_dir("/")
        .spawn();
    match relaunch {
        Ok(_) => std::process::exit(0),
        Err(e) => eprintln!("could not start {}: {e}", old.display()),
    }
}

/// The bundle this is running from and the volume it's on, if that is a
/// mounted disk image.
#[cfg(target_os = "macos")]
fn disk_image() -> Option<(PathBuf, PathBuf)> {
    use std::os::unix::ffi::OsStrExt;

    let exe = std::env::current_exe().ok()?;
    let bundle = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"))?;
    let path = std::ffi::CString::new(bundle.as_os_str().as_bytes()).ok()?;
    let mut fs = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `path` is NUL-terminated, and statfs fills `fs` in when it
    // returns 0, with a NUL-terminated `f_mntonname`.
    let (read_only, volume) = unsafe {
        if libc::statfs(path.as_ptr(), fs.as_mut_ptr()) != 0 {
            return None;
        }
        let fs = fs.assume_init();
        let volume = std::ffi::CStr::from_ptr(fs.f_mntonname.as_ptr());
        (
            fs.f_flags & libc::MNT_RDONLY as u32 != 0,
            PathBuf::from(std::ffi::OsStr::from_bytes(volume.to_bytes())),
        )
    };
    (read_only && volume.starts_with("/Volumes")).then(|| (bundle.to_owned(), volume))
}

/// The installed copy of this app, if it's one without Velopack's updater.
#[cfg(target_os = "macos")]
fn old_copy(bundle: &Path) -> Option<PathBuf> {
    let name = bundle.file_name()?;
    let home = directories_next::UserDirs::new().map(|d| d.home_dir().to_owned());
    [Some(PathBuf::from("/")), home]
        .into_iter()
        .flatten()
        .map(|dir| dir.join("Applications").join(name))
        .find(|app| {
            // Ours isn't the only app called Tango.
            std::fs::read_to_string(app.join("Contents/Info.plist")).is_ok_and(|plist| plist.contains("net.n1gp.Tango"))
                && !app.join("Contents/MacOS/UpdateMac").exists()
        })
}

#[cfg(target_os = "macos")]
fn replace_bundle(new: &Path, old: &Path) -> anyhow::Result<()> {
    // Beside the old one, so that it's a rename away from being in place.
    let incoming = old.with_extension("app.new");
    let outgoing = old.with_extension("app.old");
    let _ = std::fs::remove_dir_all(&incoming);
    let _ = std::fs::remove_dir_all(&outgoing);
    let copied = std::process::Command::new("/usr/bin/ditto")
        .args([new, &incoming])
        .status()
        .map_err(anyhow::Error::from)
        .and_then(|status| {
            anyhow::ensure!(status.success(), "ditto: {status}");
            Ok(())
        });
    let replaced = copied.and_then(|()| {
        std::fs::rename(old, &outgoing)?;
        std::fs::rename(&incoming, old).inspect_err(|_| {
            let _ = std::fs::rename(&outgoing, old);
        })?;
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&incoming);
    let _ = std::fs::remove_dir_all(&outgoing);
    replaced
}

/// Uninstall the copy the old installer left in `%LOCALAPPDATA%\Programs`,
/// and lead whatever pointed there to the new one. Runs as Velopack's install
/// hook, after it has made its own shortcuts.
#[cfg(target_os = "windows")]
pub fn remove_nsis_install() {
    use std::os::windows::process::CommandExt;

    let Some(dir) = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join(r"Programs\Tango")) else {
        return;
    };
    let uninstaller = dir.join("uninstall.exe");
    if !uninstaller.exists() {
        return;
    }

    // The uninstaller deletes the new shortcuts too: they have the same name
    // as the old ones.
    let desktop = directories_next::UserDirs::new().and_then(|d| d.desktop_dir().map(PathBuf::from));
    let microsoft = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Microsoft"));
    let start_menu = microsoft.as_ref().map(|d| d.join(r"Windows\Start Menu\Programs"));
    // Where the taskbar keeps its pins, among others.
    let pinned = microsoft.as_ref().map(|d| d.join(r"Internet Explorer\Quick Launch"));
    let made_by_setup: Vec<PathBuf> = [&desktop, &start_menu]
        .into_iter()
        .flatten()
        .map(|d| d.join("Tango.lnk"))
        .filter(|path| path.exists())
        .collect();
    let new_shortcut = made_by_setup.iter().find_map(|path| std::fs::read(path).ok());
    let left_behind = [desktop, start_menu, pinned]
        .into_iter()
        .flatten()
        .flat_map(|dir| shortcuts_in(&dir))
        .filter(|path| std::fs::read(path).is_ok_and(|shortcut| leads_to_nsis_install(&shortcut)));
    let shortcuts: Vec<PathBuf> = left_behind.chain(made_by_setup).collect();

    // `_?=` keeps the uninstaller in place rather than running from a copy in
    // %TEMP%, so this waits for it. It has to come last, and NSIS wants it
    // unquoted even when the path has spaces.
    let _ = std::process::Command::new(&uninstaller)
        .raw_arg(format!("/S _?={}", dir.display()))
        .status();
    // Running in place, it can't delete itself or the folder it's in.
    let _ = std::fs::remove_file(&uninstaller);
    let _ = std::fs::remove_dir(&dir);

    if let Some(new_shortcut) = new_shortcut {
        for path in shortcuts {
            let _ = std::fs::write(path, &new_shortcut);
        }
    }
}

#[cfg(target_os = "windows")]
fn shortcuts_in(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                shortcuts_in(&path)
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
                vec![path]
            } else {
                vec![]
            }
        })
        .collect()
}

/// A shortcut spells its target out in the system's code page, in UTF-16, or
/// both. This end of the path is the same in any code page.
#[cfg(target_os = "windows")]
fn leads_to_nsis_install(shortcut: &[u8]) -> bool {
    let narrow = br"programs\tango\tango.exe".to_vec();
    let wide: Vec<u8> = narrow.iter().flat_map(|&b| [b, 0]).collect();
    let shortcut = shortcut.to_ascii_lowercase();
    [narrow, wide]
        .iter()
        .any(|target| shortcut.windows(target.len()).any(|bytes| bytes == target))
}
