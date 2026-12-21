//! What the app asks of the system it runs on, said once for both: a
//! desktop (threads, the file manager, the clipboard crate) or a browser
//! (see [`crate::web`]).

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
    #[cfg(not(target_arch = "wasm32"))]
    {
        opener::open(url).map_err(|e| e.to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::open_url(url)
    }
}

/// Open a folder in the file manager, making it first if it isn't there
/// yet. (A browser has no folders to show: there, the app offers its
/// files some other way, and never asks.)
pub fn open_folder(folder: &Path) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        opener::open(folder).map_err(|e| e.to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        Err(format!("a page has no folders to show {}", folder.display()))
    }
}

/// Show a file in the file manager; in a browser, hand it over as a
/// download.
pub fn reveal(path: &Path) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        opener::reveal(path).map_err(|e| e.to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        use tango_library::storage::Storage as _;
        let bytes = crate::library::STORAGE.read(path).map_err(|e| e.to_string())?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        crate::web::download(&bytes, &name);
        Ok(())
    }
}

/// The clipboard, reached the first time it's wanted.
#[derive(Default)]
pub struct Clipboard {
    #[cfg(not(target_arch = "wasm32"))]
    inner: std::cell::RefCell<Option<arboard::Clipboard>>,
}

impl Clipboard {
    pub fn text(&self, text: String) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.with(|c| c.set_text(text))
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::copy_text(&text)
        }
    }

    /// `text`, and `html` where the clipboard keeps both (pasted where
    /// formatting goes, the table comes with it).
    pub fn rich_text(&self, text: String, html: String) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.with(|c| c.set_html(html, Some(text)))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = html;
            crate::web::copy_text(&text)
        }
    }

    pub fn image(&self, picture: image::RgbaImage) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.with(|c| {
                c.set_image(arboard::ImageData {
                    width: picture.width() as usize,
                    height: picture.height() as usize,
                    bytes: picture.into_raw().into(),
                })
            })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let mut png = vec![];
            picture
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .map_err(|e| e.to_string())?;
            crate::web::copy_png(&png)
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn with(&self, put: impl FnOnce(&mut arboard::Clipboard) -> Result<(), arboard::Error>) -> Result<(), String> {
        let mut clipboard = self.inner.borrow_mut();
        if clipboard.is_none() {
            *clipboard = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        put(clipboard.as_mut().unwrap()).map_err(|e| e.to_string())
    }
}
