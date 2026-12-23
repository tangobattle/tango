//! The Replays screen: the matches recorded, the one chosen with both
//! players' builds and its match's HP, watching it (now or queued), and
//! rendering it to a video.

use super::analysis::{Analysis, Analyzed};
use super::{in_words, report, with, App, Pick};
use crate::host::Turn;
use crate::library::{self, STORAGE};
use crate::session;
use crate::t;
use slint::ComponentHandle;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tango_gamesupport_common_dataview::model::{self, SaveModel};
use tango_library::replays::{ReplayStats, ScannedReplay};
use tango_library::storage::Storage as _;
use tango_library::{game, patch};
use tango_match::analysis::MatchStats;
use tango_ui::Part;
use tango_ui::{Control, PickRow};
use tango_window::{QueueRow, RenderRound, RenderState, ReplayRow, ReplaysView};
use unic_langid::LanguageIdentifier;

/// How long ago the replays shown were recorded, at most.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum When {
    #[default]
    Any,
    Day,
    Week,
    Month,
    Year,
}

impl When {
    pub(super) const ALL: [When; 5] = [When::Any, When::Day, When::Week, When::Month, When::Year];

    fn holds(self, ts_ms: u64) -> bool {
        let days: u64 = match self {
            When::Any => return true,
            When::Day => 1,
            When::Week => 7,
            When::Month => 30,
            When::Year => 365,
        };
        let now = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        ts_ms >= now.saturating_sub(days * 24 * 60 * 60 * 1000)
    }
}

#[derive(Default)]
pub(super) struct Replays {
    /// The family shown, or all.
    family: Option<String>,
    when: When,
    search: String,
    incomplete: bool,
    /// The replays listed, in the list's order.
    paths: Vec<PathBuf>,
    chosen: Option<PathBuf>,
    /// Whose build shows: 0 the one who recorded it, 1 the other.
    side: usize,
    /// Both players' builds, read for the replay they are of.
    builds: Option<(PathBuf, [Option<SaveModel>; 2])>,
    /// How long each replay is and whether it is whole, as counted.
    stats: HashMap<PathBuf, ReplayStats>,
    counting: bool,
    scanning: bool,
    scanned: bool,
    /// A replay to watch once the patches it needs are here.
    watch_after: Option<PathBuf>,
    /// The replays to watch after this one, in order (one may be twice).
    pub(super) queue: Vec<PathBuf>,
    /// Each replay's match as its analysis has it so far, and whether it
    /// is all there.
    analyses: HashMap<PathBuf, (MatchStats, bool)>,
    /// The replay being analyzed, and what stops it.
    analyzing: Option<(PathBuf, Arc<AtomicBool>)>,
    /// Replays whose analysis failed: tried again when next chosen.
    unanalyzable: HashSet<PathBuf>,
    /// Streamer mode: the replay whose chart was asked for.
    revealed: Option<PathBuf>,
    pub(super) render: Render,
}

/// A render of a replay to a video: what it will be, and the one going.
pub(super) struct Render {
    pub(super) open: bool,
    /// A clip of the replay being watched, rather than a whole replay.
    clip: Option<ClipSpan>,
    /// The scale the picture is blown up by, or 0 for it as it is.
    scale: u8,
    twosided: bool,
    /// Which of the match's sections go in, setup first if it has one.
    rounds: Vec<bool>,
    /// The render the dialog shows, of those going (or ended and not yet
    /// seen): one started from it, or the chosen replay's.
    job: Option<u64>,
    /// Every render going on, or ended while no one looked; and the
    /// number the next is known by.
    jobs: Vec<RenderJob>,
    next: u64,
}

impl Default for Render {
    fn default() -> Self {
        Render {
            open: false,
            clip: None,
            scale: 5,
            twosided: false,
            rounds: vec![],
            job: None,
            jobs: vec![],
            next: 0,
        }
    }
}

struct RenderJob {
    id: u64,
    /// The whole replay rather than a clip of it.
    whole: bool,
    replay: PathBuf,
    canceller: tango_replay_renderer::Canceller,
    progress: (usize, usize),
    stopping: bool,
    /// How it ended: the file written, or why not.
    result: Option<Result<PathBuf, String>>,
}

impl Render {
    /// The render the dialog shows.
    fn shown(&self) -> Option<&RenderJob> {
        self.jobs.iter().find(|j| Some(j.id) == self.job)
    }

    fn shown_mut(&mut self) -> Option<&mut RenderJob> {
        self.jobs.iter_mut().find(|j| Some(j.id) == self.job)
    }

    /// A render, kept and shown.
    fn add(&mut self, mut job: RenderJob) -> u64 {
        let id = self.next;
        self.next += 1;
        job.id = id;
        self.jobs.push(job);
        self.job = Some(id);
        id
    }

    /// How far a whole replay's render has gone, if one is going.
    fn going(&self, replay: &Path) -> Option<f32> {
        let job = self
            .jobs
            .iter()
            .find(|j| j.whole && j.result.is_none() && j.replay == replay)?;
        let (done, total) = job.progress;
        Some(if total == 0 { 0.0 } else { done as f32 / total as f32 })
    }
}

/// Ticks a page renders before it gives the browser a turn.
#[cfg(target_arch = "wasm32")]
const RENDER_SLICE_TICKS: usize = 8;

impl App {
    /// Read the replays again (the folder may have new ones).
    pub(super) fn rescan_replays(&mut self) {
        if std::mem::replace(&mut self.replays.scanning, true) {
            return;
        }
        let work = library::scan_replays(self.library.catalog.clone(), self.config.library.clone());
        self.after(work, |app, ()| {
            app.replays.scanning = false;
            app.replays.scanned = true;
            app.count_replays();
            app.show_replays();
        });
    }

    /// Count how long the replays not counted yet are, off the window's
    /// thread, the list filling in as it goes.
    fn count_replays(&mut self) {
        if self.replays.counting {
            return;
        }
        let paths: Vec<PathBuf> = self
            .library
            .catalog
            .replays
            .read()
            .iter()
            .map(|r| r.path.clone())
            .filter(|p| !self.replays.stats.contains_key(p))
            .collect();
        if paths.is_empty() {
            return;
        }
        self.replays.counting = true;
        let cache = self.config.library.cache_path();
        let folder = self.config.library.replays_path();
        let (tell, mut news) = tokio::sync::mpsc::unbounded_channel();
        let mut paths = paths.into_iter();
        let mut counted = vec![];
        let count = move || {
            let Some(path) = paths.next() else {
                let _ = tell.send(std::mem::take(&mut counted));
                return Turn::Done;
            };
            let Ok(mut stats) = tango_library::replays::compute_stats(&STORAGE, &path) else {
                return Turn::More;
            };
            // (Rounds only a match's analysis knows: one may be kept.)
            stats.round_count =
                tango_library::stats::load_match_stats(&STORAGE, &cache, &folder, &path).map(|s| s.rounds.len() as u32);
            counted.push((path, stats));
            if counted.len() == 32 && tell.send(std::mem::take(&mut counted)).is_err() {
                return Turn::Done;
            }
            Turn::More
        };
        crate::host::by_turns(count);
        let me = self.me.clone();
        let listen = async move {
            while let Some(counted) = news.recv().await {
                with(&me, move |app| {
                    app.replays.stats.extend(counted);
                    app.show_replays();
                });
            }
            with(&me, |app| app.replays.counting = false);
        };
        if let Err(e) = slint::spawn_local(listen) {
            log::error!("nothing follows the count: {e}");
        }
    }

    pub(super) fn show_replays(&mut self) {
        let lang = &self.config.language;
        self.ui.global::<ReplaysView>().set_in_lobby(self.in_lobby());
        let folder = self.config.library.replays_path();
        let scanned = self.library.catalog.replays.read();
        let state = &mut self.replays;
        let query = state.search.trim().to_lowercase();
        let mut shown: Vec<&ScannedReplay> = scanned
            .iter()
            .filter(|r| {
                let family = r.local_side().and_then(|s| s.game_info.as_ref()).map(|g| &g.rom_family);
                state.family.as_ref().is_none_or(|f| Some(f) == family)
            })
            .filter(|r| state.when.holds(r.metadata.ts))
            .filter(|r| state.incomplete || state.stats.get(&r.path).is_some_and(|s| s.is_complete))
            .filter(|r| {
                query.is_empty() || {
                    let hay = haystack(lang, &folder, r);
                    query.split_whitespace().all(|term| hay.contains(term))
                }
            })
            .collect();
        // (Newest first.)
        shown.sort_by(|a, b| b.metadata.ts.cmp(&a.metadata.ts).then_with(|| a.path.cmp(&b.path)));
        let rows = shown
            .iter()
            .map(|r| {
                let stats = state.stats.get(&r.path);
                let mut side = stats.map(|s| format_tick(s.tick_count)).unwrap_or_default();
                if let Some(n) = stats.and_then(|s| s.round_count) {
                    side = format!("{}  ·  {side}", t!(lang, "replays-round-count", count = n as i64));
                }
                let cut = stats.is_some_and(|s| !s.is_complete);
                if cut {
                    side = format!("{side}  ·  {}", t!(lang, "replays-incomplete"));
                }
                ReplayRow {
                    title: format_ts(r.metadata.ts, "%Y-%m-%d %H:%M").into(),
                    caption: caption(lang, r).into(),
                    side: side.into(),
                    cut,
                    export: state.render.going(&r.path).unwrap_or(-1.0),
                }
            })
            .collect();
        let view = self.ui.global::<ReplaysView>();
        view.set_rows(crate::build_view::list(rows));
        let paths: Vec<PathBuf> = shown.iter().map(|r| r.path.clone()).collect();
        view.set_selected(
            state
                .chosen
                .as_ref()
                .and_then(|c| paths.iter().position(|p| p == c))
                .map_or(-1, |at| at as i32),
        );
        view.set_game(
            state
                .family
                .as_ref()
                .map(|f| game::family_display_name(lang, f))
                .unwrap_or_else(|| t!(lang, "replays-filter-all-games"))
                .into(),
        );
        view.set_when(when_name(lang, state.when).into());
        view.set_search(state.search.as_str().into());
        view.set_incomplete(state.incomplete);
        let note = if !state.scanned {
            t!(lang, "replays-scanning")
        } else {
            String::new()
        };
        view.set_note(note.into());
        state.paths = paths;

        // The replay chosen.
        let chosen = state
            .chosen
            .as_ref()
            .and_then(|c| scanned.iter().find(|r| &r.path == c));
        let Some(r) = chosen else {
            view.set_shown(false);
            return;
        };
        let nickname = |side: Option<&tango_replay::metadata::Side>| {
            side.map(|s| s.nickname.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| "?".into())
        };
        let (you, opponent) = (nickname(r.local_side()), nickname(r.remote_side()));
        view.set_shown(true);
        view.set_title(format!("{you}  vs  {opponent}").into());
        view.set_you(you.into());
        view.set_opponent(opponent.into());
        let side_game = |side: Option<&tango_replay::metadata::Side>| -> String {
            let Some(info) = side.and_then(|s| s.game_info.as_ref()) else {
                return String::new();
            };
            let name = match game::find_for_replay_side(info) {
                Ok(g) => game::display_name(lang, g),
                Err(_) => info.rom_family.clone(),
            };
            match &info.patch {
                Some(p) => format!("{name}  ·  {} {}", p.name, p.version),
                None => name,
            }
        };
        view.set_you_game(side_game(r.local_side()).into());
        view.set_opponent_game(side_game(r.remote_side()).into());
        // When, what match, how many rounds and how long.
        let family = r
            .local_side()
            .and_then(|s| s.game_info.as_ref())
            .map(|g| g.rom_family.clone())
            .unwrap_or_default();
        let mut meta = vec![
            format_ts(r.metadata.ts, "%Y-%m-%d %H:%M:%S"),
            game::match_type_name(
                lang,
                &family,
                r.metadata.match_type as u8,
                r.metadata.match_subtype as u8,
            ),
        ];
        let stats = state.stats.get(&r.path);
        if let Some(n) = stats.and_then(|s| s.round_count) {
            meta.push(t!(lang, "replays-round-count", count = n as i64));
        }
        if let Some(s) = stats {
            meta.push(format_tick(s.tick_count));
            if !s.is_complete {
                meta.push(t!(lang, "replays-incomplete"));
            }
        }
        view.set_meta(meta.join("  ·  ").into());
        let file = r
            .path
            .strip_prefix(&folder)
            .unwrap_or(&r.path)
            .to_string_lossy()
            .into_owned();
        view.set_file(file.into());

        // Whether it can be watched: both games here, and their patches
        // here or to be fetched.
        let (can, note, fetch) = self.watchable(r);
        let view = self.ui.global::<ReplaysView>();
        view.set_can_watch(can);
        view.set_watch_note(note.into());
        view.set_watch_fetch(fetch);
        let path = r.path.clone();
        drop(scanned);
        let have = self.replays.builds.as_ref().is_some_and(|(p, _)| *p == path);
        if !have {
            self.read_builds(path.clone());
        }
        self.show_replay_build();
        if !self.replays.analyses.contains_key(&path) && !self.replays.unanalyzable.contains(&path) {
            self.analyze(path);
        }
        self.show_chart();
        self.show_queue();
    }

    /// The pointer on the chart: what it has there.
    pub(super) fn chart_hover(&self, at: i32, x: f32) {
        let view = self.ui.global::<ReplaysView>();
        view.set_chart_readout_at(at);
        view.set_chart_readout_x(x);
        let readout = (|| {
            let path = self.replays.chosen.as_ref()?;
            let (stats, _) = self.replays.analyses.get(path)?;
            let total = self.replays.stats.get(path).map(|s| s.tick_count);
            crate::chart::readout(&self.config.language, stats, total, usize::try_from(at).ok()?, x)
        })();
        view.set_chart_readout(readout.unwrap_or_default().into());
    }

    /// The chosen replay's match, round by round.
    fn show_chart(&self) {
        let lang = &self.config.language;
        let view = self.ui.global::<ReplaysView>();
        let Some(path) = &self.replays.chosen else { return };
        view.set_chart_masked(self.config.host.streamer_mode && self.replays.revealed.as_ref() != Some(path));
        let total = self.replays.stats.get(path).map(|s| s.tick_count);
        let (rounds, max_hp) = match self.replays.analyses.get(path) {
            Some((stats, _)) => crate::chart::rounds(lang, stats, total),
            None => (vec![], 0),
        };
        let note = if !rounds.is_empty() {
            String::new()
        } else if self.replays.unanalyzable.contains(path) || self.replays.analyses.contains_key(path) {
            t!(lang, "replays-chart-none")
        } else {
            t!(lang, "replays-analyzing")
        };
        view.set_chart_note(note.into());
        view.set_max_hp(
            if max_hp > 0 {
                format!("{max_hp} HP")
            } else {
                String::new()
            }
            .into(),
        );
        view.set_chart(crate::build_view::list(rounds));
    }

    /// Analyze a replay's match, off the window's thread: kept if it was
    /// before, else simulated through, the chart drawing itself in as it
    /// goes. One at a time: choosing another stops the last.
    fn analyze(&mut self, path: PathBuf) {
        if self.replays.analyzing.as_ref().is_some_and(|(p, _)| *p == path) {
            return;
        }
        if let Some((_, stop)) = self.replays.analyzing.take() {
            stop.store(true, Ordering::Relaxed);
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.replays.analyzing = Some((path.clone(), stop.clone()));
        let catalog = self.library.catalog.clone();
        let config = self.config.library.clone();
        let (tell, mut news) = tokio::sync::mpsc::unbounded_channel();
        let mut analysis = Analysis::new(catalog, config, path.clone(), stop, tell);
        crate::host::by_turns(move || analysis.turn());
        let me = self.me.clone();
        let listen = async move {
            while let Some(news) = news.recv().await {
                let path = path.clone();
                with(&me, move |app| app.analyzed(path, news));
            }
        };
        if let Err(e) = slint::spawn_local(listen) {
            log::error!("nothing follows the analysis: {e}");
        }
    }

    fn analyzed(&mut self, path: PathBuf, news: Analyzed) {
        let state = &mut self.replays;
        let current = state.analyzing.as_ref().is_some_and(|(p, _)| *p == path);
        match news {
            // (A stopped analysis's last words are let go.)
            Analyzed::Partly(_) if !current => return,
            Analyzed::Partly(stats) => {
                state.analyses.insert(path.clone(), (stats, false));
            }
            Analyzed::Done(stats) => {
                if current {
                    state.analyzing = None;
                }
                match stats {
                    Some(stats) => {
                        if let Some(counted) = state.stats.get_mut(&path) {
                            counted.round_count = Some(stats.rounds.len() as u32);
                        }
                        state.analyses.insert(path.clone(), (stats, true));
                        state.unanalyzable.remove(&path);
                    }
                    None if current => {
                        state.analyses.remove(&path);
                        state.unanalyzable.insert(path.clone());
                    }
                    None => {
                        // (Stopped for another: tried again when chosen.)
                        if state.analyses.get(&path).is_some_and(|(_, whole)| !whole) {
                            state.analyses.remove(&path);
                        }
                        return;
                    }
                }
                if self.replays.chosen.as_ref() == Some(&path) {
                    self.show_replays();
                }
            }
        }
        if self.replays.chosen.as_ref() == Some(&path) {
            self.show_chart();
            if self.replays.render.open {
                self.show_render();
            }
        }
    }

    /// The queue, under the list.
    pub(super) fn show_queue(&self) {
        let lang = &self.config.language;
        let scanned = self.library.catalog.replays.read();
        let rows: Vec<QueueRow> = self
            .replays
            .queue
            .iter()
            .map(|path| match scanned.iter().find(|r| r.path == *path) {
                Some(r) => QueueRow {
                    title: format_ts(r.metadata.ts, "%Y-%m-%d %H:%M").into(),
                    caption: caption(lang, r).into(),
                    gone: false,
                },
                None => QueueRow {
                    title: path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default()
                        .into(),
                    caption: t!(lang, "replays-queue-missing").into(),
                    gone: true,
                },
            })
            .collect();
        let view = self.ui.global::<ReplaysView>();
        view.set_queue_title(
            t!(lang, "replays-queue-count", n = rows.len() as i64)
                .to_uppercase()
                .into(),
        );
        view.set_queue(crate::build_view::list(rows));
    }

    /// Watch what is next in the queue, ending what plays.
    pub(super) fn watch_next(&mut self) {
        if self.replays.queue.is_empty() {
            return;
        }
        let next = self.replays.queue.remove(0);
        let speed = self.playing.as_ref().map(|p| p.speed());
        self.end_game();
        self.replays.chosen = Some(next.clone());
        self.show_replays();
        self.watch(next);
        if let (Some(speed), Some(playing)) = (speed, &mut self.playing) {
            playing.set_speed(speed);
        }
    }

    /// The render's settings and how it goes, over the screen.
    pub(super) fn show_render(&self) {
        let lang = &self.config.language;
        let render = &self.replays.render;
        let view = self.ui.global::<ReplaysView>();
        view.set_rendering(render.open);
        let replay = (render.shown().map(|j| &j.replay))
            .or(render.clip.as_ref().map(|c| &c.replay))
            .or(self.replays.chosen.as_ref());
        let mut title = replay
            .and_then(|p| {
                self.library
                    .catalog
                    .replays
                    .read()
                    .iter()
                    .find(|r| r.path == *p)
                    .map(|r| caption(lang, r))
            })
            .unwrap_or_default();
        if let Some(clip) = &render.clip {
            title = format!("{title}  ·  {} – {}", format_tick(clip.start), format_tick(clip.end));
        }
        view.set_render_title(title.into());
        view.set_render_scale(
            if render.scale == 0 {
                t!(lang, "replays-export-scale-raw")
            } else {
                format!("{}×", render.scale)
            }
            .into(),
        );
        view.set_render_twosided(render.twosided);
        let sections = self.render_sections();
        let rounds: Vec<RenderRound> = sections
            .iter()
            .zip(render.rounds.iter().chain(std::iter::repeat(&true)))
            .map(|(text, on)| RenderRound {
                text: text.as_str().into(),
                on: *on,
            })
            .collect();
        view.set_render_rounds(crate::build_view::list(rounds));
        let analyzing = sections.is_empty()
            && render.clip.is_none()
            && self
                .replays
                .chosen
                .as_ref()
                .is_some_and(|p| !self.replays.unanalyzable.contains(p));
        view.set_render_rounds_note(
            if analyzing {
                t!(lang, "replays-export-rounds-analyzing")
            } else {
                String::new()
            }
            .into(),
        );
        let (state, progress, message, stopping) = match render.shown() {
            None => (RenderState::Form, 0.0, String::new(), false),
            Some(job) => match &job.result {
                None => {
                    let (done, total) = job.progress;
                    let fraction = if total == 0 { 0.0 } else { done as f32 / total as f32 };
                    let message = format!(
                        "{}  {}%",
                        t!(lang, "replays-export-progress"),
                        (fraction * 100.0) as u32
                    );
                    (RenderState::Rendering, fraction, message, job.stopping)
                }
                Some(Ok(path)) => (
                    RenderState::Done,
                    1.0,
                    // (A phone's is a copy of the app's own, handed over.)
                    if cfg!(phone) {
                        t!(lang, "replays-export-success")
                    } else {
                        format!("{}\n{}", t!(lang, "replays-export-success"), path.display())
                    },
                    false,
                ),
                Some(Err(e)) => (
                    RenderState::Failed,
                    0.0,
                    t!(lang, "replays-export-error", error = e.as_str()),
                    false,
                ),
            },
        };
        view.set_render_state(state);
        view.set_render_progress(progress);
        view.set_render_message(message.into());
        view.set_render_stopping(stopping);
    }

    /// The chosen replay's sections, as its whole analysis has them: none
    /// until it is whole, and none for a match of one round.
    fn render_sections(&self) -> Vec<String> {
        let lang = &self.config.language;
        // (A clip has none to choose.)
        if self.replays.render.clip.is_some() {
            return vec![];
        }
        let Some((stats, true)) = self.replays.chosen.as_ref().and_then(|p| self.replays.analyses.get(p)) else {
            return vec![];
        };
        let setup = stats.has_setup();
        let count = stats.rounds.len() + setup as usize;
        if count < 2 {
            return vec![];
        }
        (0..count)
            .map(|i| {
                if setup && i == 0 {
                    t!(lang, "replays-export-setup")
                } else {
                    t!(lang, "session-results-round", number = (i + 1 - setup as usize) as i64)
                }
            })
            .collect()
    }

    /// Render the clip marked on the replay being watched.
    pub(super) fn open_clip_render(&mut self) {
        // (A render going on is finished first.)
        // (A clip's render going on shows, to be seen through first.)
        let render = &mut self.replays.render;
        if let Some(going) = render.jobs.iter().find(|j| !j.whole && j.result.is_none()) {
            render.job = Some(going.id);
            self.open_render();
            return;
        }
        let Some(clip) = self.clip() else { return };
        self.replays.render.job = None;
        self.replays.render.clip = Some(clip);
        self.open_render();
    }

    pub(super) fn open_render(&mut self) {
        let sections = self.render_sections().len();
        let chosen = self.replays.chosen.clone();
        let render = &mut self.replays.render;
        // (The chosen replay's render, going or ended unseen, shows.)
        if render.job.is_none() && render.clip.is_none() {
            render.job = render
                .jobs
                .iter()
                .rev()
                .find(|j| j.whole && Some(&j.replay) == chosen.as_ref())
                .map(|j| j.id);
        }
        if render.job.is_none() && render.rounds.len() != sections {
            render.rounds = vec![true; sections];
        }
        render.open = true;
        let main = match render.shown() {
            Some(job) if job.result.is_none() => Control::RenderStop,
            Some(_) => Control::RenderClose,
            None => Control::RenderSave,
        };
        self.nav.open(Part::Render, super::Key::new(main, 0));
        self.show_render();
        self.show_hints();
    }

    pub(super) fn close_render(&mut self) {
        let render = &mut self.replays.render;
        render.open = false;
        // (A render ended is done with once seen; one going goes on, its
        // replay's row showing how far.)
        let seen = render.job.take();
        render.jobs.retain(|j| Some(j.id) != seen || j.result.is_none());
        render.clip = None;
        self.nav.close(Part::Render);
        self.show_render();
        self.show_hints();
    }

    /// A control of the render.
    pub(super) fn activate_render(&mut self, id: Control, at: usize) {
        let lang = &self.config.language;
        match id {
            Control::RenderScale => {
                let rows = (0..=10u8)
                    .map(|scale| PickRow {
                        text: if scale == 0 {
                            t!(lang, "replays-export-scale-raw")
                        } else {
                            format!("{scale}×")
                        }
                        .into(),
                        on: scale == self.replays.render.scale,
                        enabled: true,
                        ..Default::default()
                    })
                    .collect();
                let on = self.replays.render.scale as usize;
                self.open_pick(Pick::RenderScale, rows, on);
                return;
            }
            Control::RenderTwosided => self.replays.render.twosided ^= true,
            Control::RenderRound => {
                let sections = self.render_sections().len();
                let rounds = &mut self.replays.render.rounds;
                rounds.resize(sections, true);
                if let Some(on) = rounds.get_mut(at) {
                    *on ^= true;
                }
            }
            Control::RenderSave => self.start_render(),
            Control::RenderStop => {
                if let Some(job) = self.replays.render.shown_mut() {
                    job.canceller.kill();
                    job.stopping = true;
                }
            }
            Control::RenderOpen => {
                if let Some(Ok(path)) = self.replays.render.shown().and_then(|j| j.result.as_ref()) {
                    report("open the render", crate::host::open_url(&path.to_string_lossy()));
                }
            }
            Control::RenderReveal => {
                if let Some(Ok(path)) = self.replays.render.shown().and_then(|j| j.result.as_ref()) {
                    report("show the render", crate::host::reveal(path));
                }
            }
            Control::RenderClose => {
                self.close_render();
                return;
            }
            _ => return,
        }
        self.show_render();
    }

    pub(super) fn pick_render_scale(&mut self, at: usize) {
        self.replays.render.scale = at.min(10) as u8;
        self.show_render();
    }

    /// Ask where the video goes, and render it there.
    fn start_render(&mut self) {
        let clip = self.replays.render.clip.clone();
        let Some(replay) = clip.as_ref().map(|c| c.replay.clone()).or(self.replays.chosen.clone()) else {
            return;
        };
        let raw = self.replays.render.scale == 0;
        let ext = tango_replay_renderer::extension(raw);
        let stem = replay
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "replay".into());
        // (A page has nowhere to ask about: the video is a download,
        // named for the replay. A phone asks once it is made.)
        #[cfg(not(desktop))]
        {
            self.render_to(replay, PathBuf::from(format!("{stem}.{ext}")));
        }
        #[cfg(desktop)]
        {
            let folder = replay
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| self.config.library.replays_path());
            let kind = tayne::files::Filter {
                kind: &ext.to_uppercase(),
                extensions: &[ext],
            };
            let chosen = tayne::files::choose_save(kind, &format!("{stem}.{ext}"), Some(&folder));
            self.after_here(chosen, move |app, chosen| {
                if let Some(output) = chosen {
                    app.render_to(replay, output);
                }
            });
        }
    }

    /// Render the dialog's replay, or its clip, to `output`.
    fn render_to(&mut self, replay: PathBuf, output: PathBuf) {
        let lang = &self.config.language;
        let clip = self.replays.render.clip.clone();
        let render = &self.replays.render;
        let raw = render.scale == 0;
        // (Its sections and their names, as the analysis has them.)
        let (marks, setup) = match self.replays.analyses.get(&replay) {
            Some((stats, true)) => (stats.round_marks(), stats.has_setup()),
            _ => (vec![], false),
        };
        let mut rounds = render.rounds.clone();
        // (A clip is whole: its rounds are what the span is.)
        if rounds.is_empty() || clip.is_some() {
            rounds = vec![true];
        }
        rounds.resize(marks.len() + 1, true);
        if !rounds.iter().any(|on| *on) {
            let error = t!(lang, "replays-export-no-rounds");
            let whole = clip.is_none();
            self.replays.render.add(RenderJob {
                id: 0,
                whole,
                replay,
                canceller: Default::default(),
                progress: (0, 0),
                stopping: false,
                result: Some(Err(error)),
            });
            self.show_render();
            return;
        }
        let titles: Vec<String> = (0..rounds.len())
            .map(|i| {
                if setup && i == 0 {
                    t!(lang, "replays-export-setup")
                } else {
                    t!(lang, "session-results-round", number = (i + 1 - setup as usize) as i64)
                }
            })
            .collect();
        let engine = match self
            .library
            .catalog
            .open_replay(&STORAGE, &self.config.library, &replay)
            .map_err(in_words)
            .and_then(|(recording, resolved)| {
                tango_session::replay::EngineReplay::new(resolved.games, resolved.roms, &recording).map_err(in_words)
            }) {
            Ok(engine) => engine,
            Err(e) => {
                let whole = clip.is_none();
                self.replays.render.add(RenderJob {
                    id: 0,
                    whole,
                    replay,
                    canceller: Default::default(),
                    progress: (0, 0),
                    stopping: false,
                    result: Some(Err(e)),
                });
                self.show_render();
                return;
            }
        };
        let canceller = tango_replay_renderer::Canceller::new();
        let swap_sides = clip.as_ref().is_some_and(|c| c.swap_sides);
        let clip = match clip {
            Some(clip) => tango_replay_renderer::Clip {
                start: clip.start,
                end: clip.end,
                snapshot: clip.snapshot,
                round_marks: clip.round_marks,
            },
            None => tango_replay_renderer::Clip {
                start: 0,
                end: engine.total_ticks(),
                snapshot: None,
                round_marks: marks,
            },
        };
        let (scale, twosided) = ((!raw).then_some(render.scale as usize), render.twosided);
        let whole = self.replays.render.clip.is_none();
        let id = self.replays.render.add(RenderJob {
            id: 0,
            whole,
            replay: replay.clone(),
            canceller: canceller.clone(),
            progress: (0, 0),
            stopping: false,
            result: None,
        });
        #[cfg(phone)]
        let output = match tayne::files::outgoing(&output.to_string_lossy()) {
            Ok(output) => output,
            Err(e) => {
                if let Some(job) = self.replays.render.shown_mut() {
                    job.result = Some(Err(e.to_string()));
                }
                self.show_render();
                return;
            }
        };
        let (tell, mut news) = tokio::sync::mpsc::unbounded_channel();
        #[cfg(not(target_arch = "wasm32"))]
        let no_ffmpeg = t!(&self.config.language, "replays-export-no-ffmpeg");
        #[cfg(not(target_arch = "wasm32"))]
        let job = move || {
            let progress = tell.clone();
            let request = tango_replay_renderer::Request {
                backend: engine.backend,
                config: engine.config,
                rounds_mask: &rounds,
                round_titles: &titles,
                clip: &clip,
                scale,
                twosided,
                swap_sides,
            };
            let written = tango_replay_renderer::render(
                request,
                || {
                    // (Read as well: a faststart MP4 moves its index.)
                    std::fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .create(true)
                        .truncate(true)
                        .open(&output)
                },
                &canceller,
                move |done, total| {
                    let _ = progress.send(Err((done, total)));
                },
            );
            let _ = tell.send(Ok(written.map(|_| output).map_err(|e| match e.needs_ffmpeg() {
                true => no_ffmpeg,
                false => in_words(e),
            })));
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(e) = std::thread::Builder::new().name("tango-render".into()).spawn(job) {
            if let Some(job) = self.replays.render.shown_mut() {
                job.result = Some(Err(e.to_string()));
            }
        }
        // In a page, in slices on the page's own loop, into memory, and
        // out as a download.
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let request = tango_replay_renderer::Request {
                backend: engine.backend,
                config: engine.config,
                rounds_mask: &rounds,
                round_titles: &titles,
                clip: &clip,
                scale,
                twosided,
                swap_sides,
            };
            let rendered = async {
                // (The dialog is drawn before the boot holds the page.)
                crate::web::yield_to_page().await;
                crate::host::engine_ready(engine.backend, 2).await;
                let open = || Ok(std::io::Cursor::new(Vec::new()));
                let mut render = tango_replay_renderer::Render::new(request, open, &canceller)?;
                loop {
                    match render.pump(RENDER_SLICE_TICKS)? {
                        tango_replay_renderer::Progress::Rendering { done, total } => {
                            let _ = tell.send(Err((done, total)));
                        }
                        tango_replay_renderer::Progress::Flushing => {}
                        tango_replay_renderer::Progress::Done(written) => return Ok(written.into_inner()),
                    }
                    // (The browser's encoders answer in these turns: a
                    // render that didn't give them would wait on them
                    // for ever.)
                    crate::web::yield_to_page().await;
                }
            };
            let rendered: Result<Vec<u8>, tango_replay_renderer::Error> = rendered.await;
            let result = rendered.map_err(in_words).and_then(|bytes| {
                let sent = tayne::files::send(&output.to_string_lossy(), &bytes);
                sent.map(|()| output).map_err(|e| e.to_string())
            });
            let _ = tell.send(Ok(result));
        });
        let me = self.me.clone();
        let listen = async move {
            while let Some(news) = news.recv().await {
                let ended = news.is_ok();
                with(&me, move |app| {
                    let render = &mut app.replays.render;
                    let Some(job) = render.jobs.iter_mut().find(|j| j.id == id) else {
                        return;
                    };
                    // (Its row's strip moves by the percent.)
                    let percent = |(done, total): (usize, usize)| (done * 100).checked_div(total);
                    let moved = match news {
                        Err(progress) => percent(std::mem::replace(&mut job.progress, progress)) != percent(progress),
                        Ok(result) => {
                            if let Err(e) = &result {
                                log::warn!("a render failed: {e}");
                            }
                            #[cfg(phone)]
                            if let Ok(video) = &result {
                                tayne::files::hand_over(video);
                            }
                            job.result = Some(result);
                            true
                        }
                    };
                    let shown = render.open && render.job == Some(id);
                    if shown {
                        app.show_render();
                    }
                    if moved && app.screen == tango_ui::Screen::Replays {
                        app.show_replays();
                    }
                });
                if ended {
                    break;
                }
            }
        };
        if let Err(e) = slint::spawn_local(listen) {
            log::error!("nothing follows the render: {e}");
        }
        self.show_render();
        self.nav.focus(Control::RenderStop, 0);
    }

    /// Whether a replay can be watched, and what to say about it.
    /// Whether a replay can be watched, why not or how its patches'
    /// downloads go, and those downloads: 0 none, 1 running (to call
    /// off), 2 failed (to try again).
    fn watchable(&self, r: &ScannedReplay) -> (bool, String, i32) {
        let lang = &self.config.language;
        // (A match can begin from a lobby at any moment.)
        if self.in_lobby() {
            return (false, t!(lang, "replays-watch-in-lobby"), 0);
        }
        let roms = self.library.catalog.roms.read();
        let patches = self.library.catalog.patches.read();
        let mut note = String::new();
        let mut fetch = 0;
        for player in 0..2 {
            let Some(info) = r.metadata.side(player).and_then(|s| s.game_info.as_ref()) else {
                return (false, t!(lang, "replay-missing-rom"), 0);
            };
            let Ok(game) = game::find_for_replay_side(info) else {
                return (false, t!(lang, "replay-missing-rom"), 0);
            };
            if !roms.contains_key(&game) {
                return (false, t!(lang, "replay-missing-rom"), 0);
            }
            let Some(p) = &info.patch else { continue };
            let Ok(version) = semver::Version::parse(&p.version) else {
                return (false, String::new(), 0);
            };
            if patches.is_installed(&p.name, &version) {
                continue;
            }
            match self.downloads.get(&(p.name.clone(), version.clone())) {
                Some(patch::Download::Running(progress)) => {
                    note = match patch::Download::Running(*progress).percent() {
                        Some(percent) => t!(lang, "replays-patch-downloading-progress", percent = percent as i64),
                        None => t!(lang, "replays-patch-downloading"),
                    };
                    fetch = fetch.max(1);
                }
                Some(patch::Download::Failed) => {
                    note = t!(lang, "replays-patch-download-failed");
                    fetch = 2;
                }
                None if patches.entry(&p.name, &version).is_none() => {
                    return (false, format!("{} {}", p.name, p.version), 0);
                }
                None => {}
            }
        }
        (true, note, fetch)
    }

    /// The chosen replay's patch downloads: called off while they run
    /// (and it isn't watched once they're done), tried again once one
    /// failed.
    fn watch_fetch(&mut self) {
        let Some(path) = self.replays.chosen.clone() else {
            return;
        };
        let scanned = self.library.catalog.replays.read();
        let Some(r) = scanned.iter().find(|r| r.path == path) else {
            return;
        };
        let (_, _, fetch) = self.watchable(r);
        let keys: Vec<patch::VersionKey> = (0..2)
            .filter_map(|player| r.metadata.side(player)?.game_info.as_ref()?.patch.as_ref())
            .filter_map(|p| Some((p.name.clone(), semver::Version::parse(&p.version).ok()?)))
            .collect();
        drop(scanned);
        match fetch {
            1 => {
                self.replays.watch_after = None;
                for key in keys {
                    if let Some(stop) = self.patches.stops.get(&key) {
                        stop.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            }
            2 => self.watch(path),
            _ => {}
        }
    }

    /// Read both players' builds of a replay, off the window's thread.
    fn read_builds(&mut self, path: PathBuf) {
        let catalog = self.library.catalog.clone();
        let config = self.config.library.clone();
        let read = {
            let path = path.clone();
            move || -> [Option<SaveModel>; 2] {
                let recording = match STORAGE
                    .open(&path)
                    .map_err(in_words)
                    .and_then(|f| tango_replay::Replay::decode(f).map_err(in_words))
                {
                    Ok(r) => r,
                    Err(e) => {
                        log::warn!("{}: {e}", path.display());
                        return [None, None];
                    }
                };
                let resolver = catalog.resolver(&STORAGE, &config);
                let seat = |player: u8| {
                    resolver
                        .preview_replay_seat(&recording, player)
                        .inspect_err(|e| log::warn!("a replay's build: {e}"))
                        .ok()
                        .map(model::from_prepared)
                };
                let local = recording.local_player_index;
                [seat(local), seat(1 - local)]
            }
        };
        let work = async move { crate::host::blocking(read).await.unwrap_or_default() };
        self.after(work, move |app, builds| {
            app.replays.builds = Some((path, builds));
            app.show_replay_build();
        });
    }

    /// The build of the player chosen, in the build's view.
    pub(super) fn show_replay_build(&mut self) {
        let has = self.replay_model().is_some();
        let view = self.ui.global::<ReplaysView>();
        view.set_side(self.replays.side as i32);
        view.set_has_build(has);
        if self.screen == tango_ui::Screen::Replays {
            self.show_build();
        }
    }

    pub(super) fn replays_chosen(&self) -> Option<&Path> {
        self.replays.chosen.as_deref()
    }

    pub(super) fn replays_side(&self) -> usize {
        self.replays.side
    }

    /// The build the Replays screen shows, if it is read.
    pub(super) fn replay_model(&self) -> Option<&SaveModel> {
        let (path, builds) = self.replays.builds.as_ref()?;
        if self.replays.chosen.as_ref() != Some(path) {
            return None;
        }
        builds.get(self.replays.side)?.as_ref()
    }

    /// A control of the screen.
    pub(super) fn activate_replays(&mut self, id: Control, at: usize) {
        let lang = &self.config.language;
        match id {
            Control::ReplaysList => {
                self.replays.chosen = self.replays.paths.get(at).cloned();
                self.show_chosen();
            }
            Control::ReplaysSide => {
                self.replays.side = at.min(1);
            }
            Control::ReplaysRevealChart => {
                self.replays.revealed = self.replays.chosen.clone();
                self.show_chart();
                return;
            }
            Control::ReplaysEnqueue => {
                if let Some(path) = self.replays.chosen.clone() {
                    self.replays.queue.push(path);
                }
                self.show_queue();
                return;
            }
            Control::ReplaysQueue => {
                if at < self.replays.queue.len() {
                    self.replays.queue.remove(at);
                }
                self.show_queue();
                return;
            }
            Control::ReplaysQueueClear => {
                self.replays.queue.clear();
                self.show_queue();
                self.nav.focus(Control::ReplaysList, 0);
                return;
            }
            Control::ReplaysQueuePlay => {
                if self.playing.is_none() && !self.in_lobby() && !self.replays.queue.is_empty() {
                    let next = self.replays.queue.remove(0);
                    self.replays.chosen = Some(next.clone());
                    self.show_replays();
                    self.watch(next);
                }
                return;
            }
            Control::ReplaysRender => {
                self.open_render();
                return;
            }
            Control::ReplaysIncomplete => self.replays.incomplete = !self.replays.incomplete,
            Control::ReplaysGame => {
                let mut families: Vec<String> = self
                    .library
                    .catalog
                    .replays
                    .read()
                    .iter()
                    .filter_map(|r| r.local_side()?.game_info.as_ref().map(|g| g.rom_family.clone()))
                    .collect();
                families.sort_by(|a, b| {
                    let key = |f: &String| game::picker_position(lang, f);
                    key(a).cmp(&key(b)).then_with(|| a.cmp(b))
                });
                families.dedup();
                let mut choices: Vec<Option<String>> = vec![None];
                choices.extend(families.into_iter().map(Some));
                let rows = choices
                    .iter()
                    .map(|f| PickRow {
                        text: match f {
                            Some(f) => game::family_display_name(lang, f),
                            None => t!(lang, "replays-filter-all-games"),
                        }
                        .into(),
                        on: *f == self.replays.family,
                        enabled: true,
                        ..Default::default()
                    })
                    .collect();
                let on = choices.iter().position(|f| *f == self.replays.family).unwrap_or(0);
                self.open_pick(Pick::ReplayGame(choices), rows, on);
                return;
            }
            Control::ReplaysWhen => {
                let rows = When::ALL
                    .iter()
                    .map(|w| PickRow {
                        text: when_name(lang, *w).into(),
                        on: *w == self.replays.when,
                        enabled: true,
                        ..Default::default()
                    })
                    .collect();
                let on = When::ALL.iter().position(|w| *w == self.replays.when).unwrap_or(0);
                self.open_pick(Pick::ReplayWhen, rows, on);
                return;
            }
            Control::ReplaysWatch => {
                if let Some(path) = self.replays.chosen.clone() {
                    self.watch(path);
                }
                return;
            }
            Control::ReplaysFetch => self.watch_fetch(),
            Control::ReplaysReveal => {
                if let Some(path) = &self.replays.chosen {
                    report("show the replay", crate::host::reveal(path));
                }
                return;
            }
            _ => return,
        }
        self.show_replays();
    }

    pub(super) fn pick_replay_game(&mut self, family: Option<String>) {
        self.replays.family = family;
        self.show_replays();
    }

    pub(super) fn pick_replay_when(&mut self, at: usize) {
        self.replays.when = When::ALL.get(at).copied().unwrap_or_default();
        self.show_replays();
    }

    pub(super) fn search_replays(&mut self, text: String) {
        self.replays.search = text;
        self.show_replays();
    }

    /// Watch a replay: once the patches it needs are fetched, if they
    /// aren't here.
    pub(super) fn watch(&mut self, path: PathBuf) {
        if self.playing.is_some() || self.in_lobby() {
            return;
        }
        let missing = self.missing_patches(&path);
        if !missing.is_empty() {
            for key in missing {
                self.fetch_patch(key);
            }
            self.replays.watch_after = Some(path);
            self.show_replays();
            return;
        }
        self.replays.watch_after = None;
        let opponent_shown = self.config.host.opponent_view != crate::config::OpponentView::Off;
        match session::replay(
            &self.library.catalog,
            &self.config.library,
            self.audio.as_ref(),
            &path,
            opponent_shown,
        ) {
            Ok(running) => {
                self.begin(running);
                if let Some(playing) = &mut self.playing {
                    playing.path = Some(path);
                }
                self.show_clip();
            }
            Err(e) => {
                log::error!("the replay didn't start: {e}");
                let lang = &self.config.language;
                let title = t!(lang, "session-failed");
                self.tell(title, e.to_string());
            }
        }
    }

    /// The library has changed: a replay waiting on its patches starts,
    /// if they are all here now.
    pub(super) fn resume_watch(&mut self) {
        let Some(path) = self.replays.watch_after.clone() else {
            return;
        };
        if self.screen != tango_ui::Screen::Replays || self.playing.is_some() {
            self.replays.watch_after = None;
            return;
        }
        let missing = self.missing_patches(&path);
        let failed = missing
            .iter()
            .any(|key| matches!(self.downloads.get(key), Some(patch::Download::Failed)));
        if failed {
            self.replays.watch_after = None;
        } else if missing.is_empty() {
            self.watch(path);
        }
    }

    /// The patches a replay needs that aren't here but can be fetched.
    fn missing_patches(&self, path: &Path) -> Vec<patch::VersionKey> {
        let scanned = self.library.catalog.replays.read();
        let Some(r) = scanned.iter().find(|r| r.path == path) else {
            return vec![];
        };
        let patches = self.library.catalog.patches.read();
        (0..2)
            .filter_map(|player| r.metadata.side(player)?.game_info.as_ref()?.patch.as_ref())
            .filter_map(|p| Some((p.name.clone(), semver::Version::parse(&p.version).ok()?)))
            .filter(|(name, version)| !patches.is_installed(name, version) && patches.entry(name, version).is_some())
            .collect()
    }
}

/// A replay's when, in local time, as `format` says.
fn format_ts(ms: u64, format: &str) -> String {
    std::time::UNIX_EPOCH
        .checked_add(std::time::Duration::from_millis(ms))
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).format(format).to_string())
        .unwrap_or_else(|| "?".into())
}

/// Ticks as the time they take at 60 a second.
/// A span of a replay to render, as marked watching it.
#[derive(Clone)]
pub(super) struct ClipSpan {
    pub(super) replay: PathBuf,
    pub(super) start: u32,
    pub(super) end: u32,
    /// The picture to start it from, if one is kept near its start.
    pub(super) snapshot: Option<std::sync::Arc<tango_match::Capture>>,
    pub(super) round_marks: Vec<u32>,
    /// The opponent's side shows.
    pub(super) swap_sides: bool,
}

pub(super) fn format_tick(tick: u32) -> String {
    let seconds = tick / 60;
    let (h, m, s) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    match h {
        0 => format!("{m}:{s:02}"),
        _ => format!("{h}:{m:02}:{s:02}"),
    }
}

/// Who played and what, under a replay's when.
fn caption(lang: &LanguageIdentifier, r: &ScannedReplay) -> String {
    let nickname = |side: Option<&tango_replay::metadata::Side>| side.map(|s| s.nickname.clone()).unwrap_or_default();
    let info = r.local_side().and_then(|s| s.game_info.as_ref());
    let game = info
        .and_then(|g| game::find_for_replay_side(g).ok())
        .map(|g| game::short_name(lang, g))
        .or_else(|| info.map(|g| g.rom_family.clone()))
        .unwrap_or_default();
    format!(
        "{game} @ {}  ·  {} vs {}",
        link_code(lang, &r.metadata.link_code),
        nickname(r.local_side()),
        nickname(r.remote_side())
    )
}

/// A replay's link code, or that it was a direct connection (which keeps
/// none).
fn link_code(lang: &LanguageIdentifier, code: &str) -> String {
    match code.is_empty() {
        true => t!(lang, "replays-direct-marker"),
        false => code.to_string(),
    }
}

/// Everything a search finds a replay by: both players, their games and
/// patches, its link code, its date and its file.
fn haystack(lang: &LanguageIdentifier, folder: &Path, r: &ScannedReplay) -> String {
    let md = &r.metadata;
    let mut parts: Vec<String> = vec![];
    for side in [md.side(0), md.side(1)].into_iter().flatten() {
        parts.push(side.nickname.clone());
        let Some(info) = side.game_info.as_ref() else { continue };
        parts.push(info.rom_family.clone());
        parts.push(game::family_display_name(lang, &info.rom_family));
        if let Ok(g) = game::find_for_replay_side(info) {
            parts.push(game::short_name(lang, g));
            parts.push(game::display_name(lang, g));
        }
        if let Some(p) = &info.patch {
            parts.push(format!("{} v{}", p.name, p.version));
        }
    }
    parts.push(md.link_code.clone());
    parts.push(format_ts(md.ts, "%Y-%m-%d"));
    parts.push(
        r.path
            .strip_prefix(folder)
            .unwrap_or(&r.path)
            .to_string_lossy()
            .into_owned(),
    );
    parts.join("\n").to_lowercase()
}

fn when_name(lang: &LanguageIdentifier, when: When) -> String {
    match when {
        When::Any => t!(lang, "replays-filter-any-time"),
        When::Day => t!(lang, "replays-filter-past-day"),
        When::Week => t!(lang, "replays-filter-past-week"),
        When::Month => t!(lang, "replays-filter-past-month"),
        When::Year => t!(lang, "replays-filter-past-year"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_read_as_minutes_and_seconds() {
        assert_eq!(format_tick(59), "0:00");
        assert_eq!(format_tick(60 * 75), "1:15");
        assert_eq!(format_tick(60 * 3725), "1:02:05");
    }

    #[test]
    fn any_time_holds_every_replay() {
        assert!(When::Any.holds(0));
        assert!(!When::Day.holds(0));
    }
}
