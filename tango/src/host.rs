//! What the app asks of the system it runs on, said once for all: a
//! desktop (threads, the file manager), a phone (see
//! [`crate::phone`]) or a browser (see [`crate::web`]).

use std::path::Path;

/// Run `work` where it won't hold the window up: on a thread of its own
/// on a desktop; in a browser, which has none to give, there and then.
/// `None` if it panicked.
pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::task::spawn_blocking(work)
            .await
            .inspect_err(|e| log::error!("a piece of work failed: {e}"))
            .ok()
    }
    #[cfg(target_arch = "wasm32")]
    {
        Some(work())
    }
}

/// What a turn of a long piece of work says next: see [`by_turns`].
pub enum Turn {
    /// There is more to do.
    More,
    /// There is, though not just yet: it waits for something.
    Later,
    Done,
}

/// How long a page works before the browser gets its turn: about half of
/// a frame, so the page still draws and answers.
#[cfg(target_arch = "wasm32")]
const TURN: std::time::Duration = std::time::Duration::from_millis(8);
/// How long after a [`Turn::Later`] it is asked again.
const LATER: std::time::Duration = std::time::Duration::from_millis(20);

/// Run a long piece of work, `turn` after `turn` (each a short one), where
/// it won't hold the window up: on a thread of its own on a desktop; in a
/// browser, between the page's own turns, and not while a game plays,
/// which needs all the page has.
pub fn by_turns(mut turn: impl FnMut() -> Turn + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    tokio::task::spawn_blocking(move || loop {
        match turn() {
            Turn::More => {}
            Turn::Later => std::thread::sleep(LATER),
            Turn::Done => break,
        }
    });
    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(async move {
        loop {
            crate::web::yield_to_page().await;
            while crate::web::pump::playing() {
                tango_platform::sleep(LATER).await;
            }
            let until = web_time::Instant::now() + TURN;
            let said = loop {
                let said = turn();
                if !matches!(said, Turn::More) || web_time::Instant::now() >= until {
                    break said;
                }
            };
            match said {
                Turn::More => {}
                Turn::Later => tango_platform::sleep(LATER).await,
                Turn::Done => break,
            }
        }
    });
}

/// Get `backend` ready to run `consoles` of its console, which in a page
/// takes some of the page's own turns: its boot, once begun, gives none.
#[cfg(target_arch = "wasm32")]
pub async fn engine_ready(backend: &(dyn tango_match::Backend + Send + Sync), consoles: u32) {
    loop {
        backend.prepare(consoles);
        if backend.ready(consoles) {
            return;
        }
        tango_platform::sleep(LATER).await;
    }
}

/// Which HTTP client fetches: reqwest on a desktop, the browser's own
/// `fetch` in a page.
#[cfg(not(target_arch = "wasm32"))]
pub fn http() -> tango_library::http::ReqwestHttp {
    tango_library::http::ReqwestHttp::new()
}

#[cfg(target_arch = "wasm32")]
pub fn http() -> crate::web::http::BrowserHttp {
    crate::web::http::BrowserHttp
}

/// Open a web page.
pub fn open_url(url: &str) -> Result<(), String> {
    #[cfg(desktop)]
    return opener::open(url).map_err(|e| e.to_string());
    #[cfg(phone)]
    return crate::phone::open_url(url);
    #[cfg(target_arch = "wasm32")]
    return crate::web::open_url(url);
}

/// Open a folder in the file manager, making it first if it isn't there
/// yet. (A browser and a phone have no folders to show: there, the app
/// offers its files some other way, and never asks.)
pub fn open_folder(folder: &Path) -> Result<(), String> {
    #[cfg(desktop)]
    {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        opener::open(folder).map_err(|e| e.to_string())
    }
    #[cfg(not(desktop))]
    {
        Err(format!("there are no folders to show {} in", folder.display()))
    }
}

/// Show a file in the file manager; in a browser, hand it over as a
/// download; on a phone, a copy of it, to keep or to send.
pub fn reveal(path: &Path) -> Result<(), String> {
    #[cfg(desktop)]
    return opener::reveal(path).map_err(|e| e.to_string());
    #[cfg(phone)]
    {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let copy = tayne::files::outgoing(&name).map_err(|e| e.to_string())?;
        std::fs::copy(path, &copy).map_err(|e| e.to_string())?;
        tayne::files::hand_over(&copy);
        Ok(())
    }
    #[cfg(target_arch = "wasm32")]
    {
        use tango_library::storage::Storage as _;
        let bytes = crate::library::STORAGE.read(path).map_err(|e| e.to_string())?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        tayne::files::send(&name, &bytes).map_err(|e| e.to_string())
    }
}

/// A file the player picked: its name and what is in it.
#[cfg(not(desktop))]
pub struct Picked {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Ask for files, through the system's own picker, with no filter (see
/// `app::files`). None come back if it is dismissed.
#[cfg(not(desktop))]
pub fn pick_files() -> impl std::future::Future<Output = std::io::Result<Vec<Picked>>> {
    let chosen = tayne::files::open(tayne::files::Filter {
        kind: "",
        extensions: &[],
    });
    async move {
        let mut picked = vec![];
        for file in chosen.await? {
            let name = file.name().to_string();
            let bytes = file.read().await?;
            picked.push(Picked { name, bytes });
        }
        Ok(picked)
    }
}
