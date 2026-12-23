//! A game running, or a replay: its session, the threads that run it (in
//! a browser, the page's pump: see [`crate::web::pump`]), its sound and,
//! playing alone, its save on disk.
//!
//! The engine is `tango-session`'s. A [`Running`]
//! session asks it to close, writes the save a last time, lets go of the
//! sound and joins its threads when it is dropped, however it ends.

use crate::audio;
use crate::library::STORAGE;
#[cfg(not(target_arch = "wasm32"))]
use crate::pace::Pacer;
use std::path::PathBuf;
use std::time::Duration;
use tango_library::loadout::Selection;
use tango_library::storage::Storage as _;
use tango_library::Catalog;
use tango_session::{pvp, replay, singleplayer, training, Session};
use web_time::Instant;

/// What a session is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Solo,
    Training,
    Replay,
    Fight,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    // (The two large ones boxed: an error is passed along a lot.)
    #[error(transparent)]
    Resolve(Box<tango_library::loadout::Error>),
    #[error(transparent)]
    Session(#[from] tango_session::Error),
    #[error(transparent)]
    Replay(Box<tango_library::replays::OpenError>),
    #[error("a thread for the game: {0}")]
    Thread(#[from] std::io::Error),
}

impl From<tango_library::loadout::Error> for Error {
    fn from(e: tango_library::loadout::Error) -> Error {
        Error::Resolve(Box::new(e))
    }
}

impl From<tango_library::replays::OpenError> for Error {
    fn from(e: tango_library::replays::OpenError) -> Error {
        Error::Replay(Box::new(e))
    }
}

/// A session, as one is kept: one that can go to another thread, on a
/// desktop. (A page's sessions hold the browser's handles, which stay on
/// the page's thread, as everything there does.)
#[cfg(not(target_arch = "wasm32"))]
type Held = Box<dyn Session + Send>;
#[cfg(target_arch = "wasm32")]
type Held = Box<dyn Session>;

pub struct Running {
    pub kind: Kind,
    session: Option<Held>,
    sound: Option<audial::Playing>,
    threads: Vec<std::thread::JoinHandle<()>>,
    /// Holds a game played alone, whatever else pauses it.
    #[cfg(not(target_arch = "wasm32"))]
    hold: std::sync::Arc<tango_session::PauseGate>,
    save: Option<SaveBackup>,
}

impl Running {
    fn new(
        kind: Kind,
        session: impl Session + tango_platform::WasmNotSend,
        stream: audio::Stream,
        output: Option<&audial::Output>,
    ) -> Running {
        // (A page's sound may start now, from what the player did.)
        #[cfg(target_arch = "wasm32")]
        if let Some(output) = output {
            output.resume();
        }
        let sound = output.map(|output| output.play(audio::output::Resampler::new(stream)));
        Running {
            kind,
            session: Some(Box::new(session)),
            sound,
            threads: vec![],
            #[cfg(not(target_arch = "wasm32"))]
            hold: std::sync::Arc::new(tango_session::PauseGate::new(false)),
            save: None,
        }
    }

    pub fn session(&self) -> &dyn Session {
        // (Taken only as it is dropped.)
        self.session.as_deref().unwrap()
    }

    pub fn as_training(&self) -> Option<&training::TrainingSession> {
        self.session().downcast_ref()
    }

    pub fn as_replay(&self) -> Option<&replay::ReplaySession> {
        self.session().downcast_ref()
    }

    pub fn as_fight(&self) -> Option<&pvp::PvpSession> {
        self.session().downcast_ref()
    }

    /// Hold the game while the app is in the background. (Not a fight:
    /// the opponent plays on.)
    #[cfg(phone)]
    pub fn hold(&self, held: bool) {
        self.hold.set(held && self.kind != Kind::Fight);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn drive(&mut self, name: &str, mut driver: impl tango_session::Drive + Send + 'static) -> std::io::Result<()> {
        // (The thread runs in the runtime: a driver may spawn on it.)
        let runtime = tokio::runtime::Handle::current();
        let hold = self.hold.clone();
        let thread = std::thread::Builder::new().name(name.to_owned()).spawn(move || {
            let _runtime = runtime.enter();
            let mut pacer = Pacer::new();
            while driver.tick() {
                pacer.wait(driver.fps_target());
                if hold.paused() {
                    while hold.paused() {
                        hold.wait();
                    }
                    pacer = Pacer::new();
                }
            }
            // Wound down, not dropped: a match's replay gets its end.
            driver.finish();
        })?;
        self.threads.push(thread);
        Ok(())
    }

    /// (A page has one thread: the game is the page's pump's.)
    #[cfg(target_arch = "wasm32")]
    fn drive(&mut self, _name: &str, driver: impl tango_session::Drive + 'static) -> std::io::Result<()> {
        crate::web::pump::start(Box::new(crate::web::pump::Plain(driver)));
        Ok(())
    }

    /// Write the save if its time has come and it changed.
    pub fn autosave(&mut self) {
        let Some(backup) = self.save.as_mut() else { return };
        if Instant::now() < backup.next_check {
            return;
        }
        backup.next_check = Instant::now() + SaveBackup::INTERVAL;
        self.flush_save();
    }

    /// Write the save if it changed.
    pub fn flush_save(&mut self) {
        let Some(session) = self.session.as_deref() else { return };
        let session: &dyn Session = session;
        let Some(backup) = self.save.as_mut() else { return };
        let game = session.local_game();
        let image = session
            .downcast_ref::<singleplayer::SinglePlayerSession>()
            .and_then(|s| s.export_save());
        backup.store(game, image.as_deref());
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(session) = &self.session {
            session.request_close();
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.hold.set(false);
        self.flush_save();
        self.sound.take();
        self.session.take();
        // Wound down, not dropped: a match's replay gets its end.
        #[cfg(target_arch = "wasm32")]
        if let Some(driver) = crate::web::pump::stop() {
            driver.finish();
        }
        for thread in self.threads.drain(..) {
            if thread.join().is_err() {
                log::error!("a game's thread panicked as it closed");
            }
        }
    }
}

/// Where a game played alone keeps its save: in memory, copied to its file
/// every few seconds and at the end, when it changed and is a save.
struct SaveBackup {
    path: PathBuf,
    writeback: singleplayer::SaveWriteback,
    next_check: Instant,
}

impl SaveBackup {
    /// Long enough to cost nothing; short enough that a crash loses
    /// seconds.
    const INTERVAL: Duration = Duration::from_secs(5);

    fn store(&mut self, game: &tango_gamesupport::Game, image: Option<&[u8]>) {
        let Some(file) = self.writeback.next_write(game, image) else {
            return;
        };
        // (Failing, it is tried again next time: a full disk doesn't end
        // the game.)
        if let Err(e) = STORAGE.write(&self.path, &file) {
            log::error!("writing {}: {e}", self.path.display());
            return;
        }
        self.writeback.mark_written(file);
    }
}

/// Play the save chosen, from its file.
pub fn solo(
    catalog: &Catalog,
    config: &tango_library::config::Config,
    output: Option<&audial::Output>,
    selection: &Selection,
) -> Result<Running, Error> {
    let resolved = catalog.resolver(&STORAGE, config).resolve(selection, None)?;
    let game = resolved.prepared.game;
    let save = resolved.sram;
    let (session, driver, stream) = singleplayer::SinglePlayerSession::new(
        game,
        resolved.rom,
        Some(save.clone()),
        // (The cart's clock is the real one, which a page has none of to
        // give a console: there it is set to the time now.)
        cfg!(target_arch = "wasm32").then(now),
        audio::MIX_SAMPLE_RATE,
    )?;
    let mut running = Running::new(Kind::Solo, session, stream, output);
    running.drive("tango-solo", driver)?;
    running.save = Some(SaveBackup {
        path: resolved.prepared.save_path,
        writeback: singleplayer::SaveWriteback::new(save),
        next_check: Instant::now() + SaveBackup::INTERVAL,
    });
    Ok(running)
}

/// Train with the save chosen: a link battle against a dummy that does
/// nothing, both sides this save as `snapshot` has it. Nothing is written
/// back.
pub fn training(
    catalog: &Catalog,
    config: &tango_library::config::Config,
    output: Option<&audial::Output>,
    selection: &Selection,
    snapshot: &[u8],
    opponent_shown: bool,
) -> Result<Running, Error> {
    let resolved = catalog.resolver(&STORAGE, config).resolve(selection, Some(snapshot))?;
    let (session, driver, stream) = training::TrainingSession::new(
        resolved.prepared.game,
        resolved.rom,
        resolved.sram,
        now(),
        rand::random(),
        audio::MIX_SAMPLE_RATE,
    );
    session.set_opponent_visible(opponent_shown);
    let mut running = Running::new(Kind::Training, session, stream, output);
    running.drive("tango-training", driver)?;
    Ok(running)
}

/// Watch the replay at `path`.
pub fn replay(
    catalog: &Catalog,
    config: &tango_library::config::Config,
    output: Option<&audial::Output>,
    path: &std::path::Path,
    opponent_shown: bool,
) -> Result<Running, Error> {
    let (recording, resolved) = catalog.open_replay(&STORAGE, config, path)?;
    let (session, workers, stream) = replay::ReplaySession::new(
        resolved.games,
        resolved.roms,
        std::sync::Arc::new(recording),
        audio::MIX_SAMPLE_RATE,
        opponent_shown,
        // (No match analysis: the screen draws none.)
        false,
        vec![],
    )?;
    #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
    let mut running = Running::new(Kind::Replay, session, stream, output);
    // (In a page, the pump's: one driver that plays, chases a seek and
    // passes the keyframes by turns.)
    #[cfg(target_arch = "wasm32")]
    crate::web::pump::start(Box::new(crate::web::pump::Replay(workers.into_driver())));
    #[cfg(not(target_arch = "wasm32"))]
    let (mut drive, seek, mut prefetch) = workers.split();
    // Three loops: the playhead at the speed chosen, and the seek's chase
    // and the keyframes' pass as fast as they go.
    #[cfg(not(target_arch = "wasm32"))]
    let hold = running.hold.clone();
    #[cfg(not(target_arch = "wasm32"))]
    let playhead = std::thread::Builder::new().name("tango-replay".into()).spawn(move || {
        use tango_session::Drive as _;
        let mut pacer = Pacer::new();
        loop {
            if hold.paused() {
                hold.wait();
                pacer = Pacer::new();
                continue;
            }
            if drive.paused() {
                // (Parked, not spinning; paused time isn't caught up.)
                drive.wait_while_paused();
                pacer = Pacer::new();
                continue;
            }
            if !drive.tick() {
                break;
            }
            pacer.wait(drive.fps_target());
        }
        drive.finish();
    })?;
    #[cfg(not(target_arch = "wasm32"))]
    running.threads.push(playhead);
    #[cfg(not(target_arch = "wasm32"))]
    let chase = std::thread::Builder::new()
        .name("tango-replay-seek".into())
        .spawn(move || {
            while seek.wait_for_request() {
                while seek.step(u32::MAX) {}
            }
        })?;
    #[cfg(not(target_arch = "wasm32"))]
    running.threads.push(chase);
    #[cfg(not(target_arch = "wasm32"))]
    let keyframes = std::thread::Builder::new()
        .name("tango-replay-keyframes".into())
        .spawn(move || while prefetch.step(256) {})?;
    #[cfg(not(target_arch = "wasm32"))]
    running.threads.push(keyframes);
    Ok(running)
}

/// A fight, made and not yet begun: made off the window's thread, as the
/// lobby hands it over; begun with [`fight`] if the lobby still wants it.
pub struct FightParts {
    session: pvp::PvpSession,
    boot: pvp::PvpBoot,
    stream: audio::Stream,
    /// Both builds as fought (mine, then the opponent's, unless they hid
    /// it), to look at during the match.
    pub setups: [Option<tango_gamesupport_common_dataview::model::SaveModel>; 2],
    /// What in the opponent's build breaks its game's rules, a line each:
    /// said even of a build they hid.
    pub opponent_broken: Vec<String>,
}

/// Make the fight the lobby agreed on.
pub async fn make_fight(
    catalog: Catalog,
    config: tango_library::config::Config,
    language: unic_langid::LanguageIdentifier,
    sample_rate: u32,
    frame_delay: u32,
    pre_match: tango_lobby::PreMatchData,
) -> Result<FightParts, Error> {
    let prepared = catalog.resolver(&STORAGE, &config).prepare_match(
        &pre_match.terms.local_settings,
        &pre_match.terms.remote_settings,
        [&pre_match.terms.local_save_data, &pre_match.terms.remote_save_data],
    )?;
    let seat = |side: &tango_library::loadout::ResolvedLoadout| pvp::Seat {
        game: side.prepared.game,
        rom: side.rom.clone(),
        sram: side.match_sram(),
    };
    let (local, remote) = (seat(&prepared.local), seat(&prepared.remote));
    let blind = pre_match.terms.remote_settings.blind_setup;
    let opponent = tango_gamesupport_common_dataview::model::from_prepared(prepared.remote.prepared);
    let opponent_broken = crate::build_view::problems(&language, &opponent);
    let setups = [
        Some(tango_gamesupport_common_dataview::model::from_prepared(
            prepared.local.prepared,
        )),
        (!blind).then_some(opponent),
    ];
    let replays = config.replays_path();
    let (session, boot, stream) = pvp::PvpSession::new(pvp::PvpSessionArgs {
        local,
        remote,
        pre_match,
        frame_delay,
        replays: Some(&ReplayFolder(replays.clone())),
        stats_sink: Some(std::sync::Arc::new(StatsCache {
            cache: config.cache_path(),
            replays,
        })),
        sample_rate,
    })
    .await?;
    Ok(FightParts {
        session,
        boot,
        stream,
        setups,
        opponent_broken,
    })
}

/// Begin a fight made: its sound bound now, its pair booted on its
/// thread's first turn.
pub fn fight(parts: FightParts, output: Option<&audial::Output>, frame_delay: u32) -> Result<Running, Error> {
    // (The delay may have changed while it was made.)
    parts.session.set_frame_delay(frame_delay);
    let mut running = Running::new(Kind::Fight, parts.session, parts.stream, output);
    running.drive("tango-fight", parts.boot)?;
    Ok(running)
}

/// Where a fight's replay is written: the replays folder.
struct ReplayFolder(PathBuf);

impl pvp::ReplayStore for ReplayFolder {
    #[cfg(not(target_arch = "wasm32"))]
    fn create(&self, name: &str) -> std::io::Result<pvp::Recording> {
        std::fs::create_dir_all(&self.0)?;
        let key = self.0.join(format!("{name}.{}", tango_replay::EXTENSION));
        let file = std::fs::File::create(&key)?;
        Ok(pvp::Recording {
            sink: Box::new(file),
            key,
        })
    }

    /// (A page's store writes a file whole: the replay is kept in memory
    /// and written as the match lets it go.)
    #[cfg(target_arch = "wasm32")]
    fn create(&self, name: &str) -> std::io::Result<pvp::Recording> {
        let key = self.0.join(format!("{name}.{}", tango_replay::EXTENSION));
        Ok(pvp::Recording {
            sink: Box::new(WholeReplay {
                path: key.clone(),
                bytes: vec![],
            }),
            key,
        })
    }
}

/// A fight's replay, written whole when the match is done with it.
#[cfg(target_arch = "wasm32")]
struct WholeReplay {
    path: PathBuf,
    bytes: Vec<u8>,
}

#[cfg(target_arch = "wasm32")]
impl std::io::Write for WholeReplay {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for WholeReplay {
    fn drop(&mut self) {
        // (A match that never began has nothing past the header.)
        if self.bytes.len() <= tango_replay::HEADER.len() {
            return;
        }
        if let Err(e) = STORAGE.write(&self.path, &self.bytes) {
            log::error!("the replay {} wasn't kept: {e}", self.path.display());
        }
    }
}

/// The time now, as the standard library has it. (Its own `now` has no
/// clock to ask in a page: the browser's is asked.)
fn now() -> std::time::SystemTime {
    let since = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .unwrap_or_default();
    std::time::UNIX_EPOCH + since
}

/// Where a fight's analysis is kept, beside the replays' others.
struct StatsCache {
    cache: PathBuf,
    replays: PathBuf,
}

impl tango_session::stats::StatsSink for StatsCache {
    fn record(&self, key: &std::path::Path, stats: &tango_match::analysis::MatchStats) -> std::io::Result<()> {
        let path = tango_library::stats::stats_path(&self.cache, &self.replays, key);
        tango_library::stats::write_match_stats(&STORAGE, &path, stats)
    }
}

/// The frame as the window shows it: a console with two screens laid out
/// as the settings say.
pub struct Presentation {
    pub arrangement: tango_match::screens::Arrangement,
    /// What the picture is scaled up through.
    pub filter: crate::video::Filter,
}

impl Presentation {
    /// `pixels` (the session's frame, RGBA) as an image, laid out.
    pub fn image(&self, session: &dyn Session, pixels: Vec<u8>) -> Option<slint::Image> {
        let layout = session.screen_layout();
        let (mut width, mut height) = layout.composite_size();
        let mut pixels = pixels;
        if layout.screens.len() > 1 && self.arrangement.rearranges() {
            if pixels.len() != (width * height * 4) as usize {
                return None;
            }
            (width, height, pixels) = self.arrangement.rearrange(&pixels, &layout);
        }
        let (pixels, width, height) = self.filter.apply(pixels, width, height);
        image_of(pixels, width, height)
    }

    /// The frame's size laid out.
    pub fn size(&self, session: &dyn Session) -> (u32, u32) {
        let layout = session.screen_layout();
        match layout.screens.len() > 1 {
            true => self.arrangement.size(&layout),
            false => layout.composite_size(),
        }
    }

    /// Where the touch screen is in the frame laid out, and its size.
    pub fn touch_screen(&self, session: &dyn Session) -> Option<((f32, f32), tango_match::Screen)> {
        let layout = session.screen_layout();
        (layout.screens.len() > 1)
            .then(|| self.arrangement.touch_screen_placement(&layout))
            .flatten()
    }
}

/// An RGBA frame as an image; `None` if it isn't that size.
pub fn image_of(pixels: Vec<u8>, width: u32, height: u32) -> Option<slint::Image> {
    if pixels.len() != (width * height * 4) as usize || width == 0 {
        return None;
    }
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(width, height);
    buffer.make_mut_bytes().copy_from_slice(&pixels);
    // (The console's pixels are opaque, whatever their alpha says.)
    for px in buffer.make_mut_slice() {
        px.a = 255;
    }
    Some(slint::Image::from_rgba8(buffer))
}

/// The game's art the picture sits on, from a Battle Network Legacy
/// Collection install, when there is one.
pub fn backdrop(game: tango_library::rom::GameRef) -> Option<slint::Image> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        static READ: RefCell<HashMap<usize, Option<slint::Image>>> = RefCell::default();
    }
    let key = game as *const _ as usize;
    if let Some(read) = READ.with_borrow(|read| read.get(&key).cloned()) {
        return read;
    }
    #[cfg(target_arch = "wasm32")]
    let image = {
        // (A page has no install to read.)
        let _ = game;
        None
    };
    #[cfg(not(target_arch = "wasm32"))]
    let image = (|| {
        let bg = game.background?;
        let bytes = tango_library::bnlc::get(bg.volume)?.read_shared_file(&format!("exe/data/bg/{}", bg.tga))?;
        // (A TGA says nothing of what it is: it is said for it.)
        let rgba = image::load_from_memory_with_format(&bytes, image::ImageFormat::Tga)
            .inspect_err(|e| log::warn!("the backdrop {}: {e}", bg.tga))
            .ok()?
            .into_rgba8();
        let (width, height) = rgba.dimensions();
        image_of(rgba.into_raw(), width, height)
    })();
    READ.with_borrow_mut(|read| read.insert(key, image.clone()));
    image
}
