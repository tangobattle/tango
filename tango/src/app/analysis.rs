//! A replay's match, analyzed in turns (see [`crate::host::by_turns`]):
//! what was kept of it before, else the replay simulated through, saying
//! what it has as it goes.

use super::in_words;
use crate::host::Turn;
use crate::library::STORAGE;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tango_library::{config::Config, stats, Catalog};
use tango_match::analysis::MatchStats;
use tango_match::AnalysisPass;
use tango_session::replay::EngineReplay;
use tokio::sync::mpsc::UnboundedSender;
use web_time::Instant;

/// How long a replay has been chosen before it is simulated: one passed
/// over on the way to another isn't.
const SETTLED: Duration = Duration::from_millis(300);
/// How often what there is so far is told: a desktop draws the chart as
/// often as the screen, a page only so that it moves.
const TELL_EVERY: Duration = Duration::from_millis(if cfg!(target_arch = "wasm32") { 250 } else { 33 });

/// What an analysis says as it goes.
pub(super) enum Analyzed {
    Partly(MatchStats),
    /// `None` if it failed, or was stopped.
    Done(Option<MatchStats>),
}

pub(super) struct Analysis {
    catalog: Catalog,
    config: Config,
    path: PathBuf,
    stop: Arc<AtomicBool>,
    tell: UnboundedSender<Analyzed>,
    begun: Instant,
    told: Instant,
    stage: Stage,
}

enum Stage {
    /// Not looked for among those kept yet.
    New,
    /// To be simulated.
    Unkept,
    /// Its engine getting ready.
    Opened(Box<EngineReplay>),
    Simulating(Box<AnalysisPass>),
    Over,
}

impl Analysis {
    pub(super) fn new(
        catalog: Catalog,
        config: Config,
        path: PathBuf,
        stop: Arc<AtomicBool>,
        tell: UnboundedSender<Analyzed>,
    ) -> Self {
        let now = Instant::now();
        Self {
            catalog,
            config,
            path,
            stop,
            tell,
            begun: now,
            told: now,
            stage: Stage::New,
        }
    }

    pub(super) fn turn(&mut self) -> Turn {
        if self.stop.load(Ordering::Relaxed) {
            return self.over(None);
        }
        self.advance().unwrap_or_else(|e| {
            log::warn!("{}: no analysis: {e}", self.path.display());
            self.over(None)
        })
    }

    fn over(&mut self, stats: Option<MatchStats>) -> Turn {
        self.stage = Stage::Over;
        let _ = self.tell.send(Analyzed::Done(stats));
        Turn::Done
    }

    fn advance(&mut self) -> Result<Turn, String> {
        match std::mem::replace(&mut self.stage, Stage::Over) {
            Stage::New => {
                let (cache, folder) = (self.config.cache_path(), self.config.replays_path());
                if let Some(stats) = stats::load_match_stats(&STORAGE, &cache, &folder, &self.path) {
                    return Ok(self.over(Some(stats)));
                }
                self.stage = Stage::Unkept;
            }
            Stage::Unkept if self.begun.elapsed() < SETTLED => {
                self.stage = Stage::Unkept;
                return Ok(Turn::Later);
            }
            Stage::Unkept => {
                let (recording, resolved) = self
                    .catalog
                    .open_replay(&STORAGE, &self.config, &self.path)
                    .map_err(in_words)?;
                let engine = EngineReplay::new(resolved.games, resolved.roms, &recording).map_err(in_words)?;
                self.stage = Stage::Opened(Box::new(engine));
            }
            Stage::Opened(engine) => {
                engine.backend.prepare(2);
                if !engine.backend.ready(2) {
                    self.stage = Stage::Opened(engine);
                    return Ok(Turn::Later);
                }
                let set = engine.backend.open_replay(engine.config).map_err(in_words)?;
                match set.analysis(&self.stop) {
                    Ok(pass) => self.stage = Stage::Simulating(Box::new(pass)),
                    Err(tango_match::Error::Cancelled) => return Ok(self.over(None)),
                    Err(e) => return Err(in_words(e)),
                }
            }
            Stage::Simulating(mut pass) => {
                if !pass.step() {
                    let stats = pass.finish();
                    self.keep(&stats);
                    return Ok(self.over(Some(stats)));
                }
                if self.told.elapsed() >= TELL_EVERY {
                    self.told = Instant::now();
                    let _ = self.tell.send(Analyzed::Partly(pass.builder().snapshot()));
                }
                self.stage = Stage::Simulating(pass);
            }
            Stage::Over => return Ok(Turn::Done),
        }
        Ok(Turn::More)
    }

    fn keep(&self, stats: &MatchStats) {
        let file = stats::stats_path(&self.config.cache_path(), &self.config.replays_path(), &self.path);
        if let Err(e) = stats::write_match_stats(&STORAGE, &file, stats) {
            log::warn!("the analysis wasn't kept: {e}");
        }
    }
}
