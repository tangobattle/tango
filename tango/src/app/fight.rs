//! Fighting someone: the link code, the connection, the lobby beside the
//! setup, and the match it hands over to.
//!
//! The connection and the lobby are `tango-lobby`'s: a connection comes
//! up in one `async fn`, and what it reports is applied
//! to the lobby's state here, on the window's thread.

use super::{with, App, Ask, Over, Screen};
use crate::build_view;
use crate::library::STORAGE;
use crate::nav::Key;
use crate::session;
use crate::t;
use futures::StreamExt;
use slint::ComponentHandle;
use tango_library::storage::Storage as _;
use tango_lobby::{compat, Event, Incoming, LinkIdent, MatchmakingParams, Phase};
use tango_match::analysis::BattleOutcome;
use tango_net_protocol::control::Settings;
use tango_ui::Part;
use tango_ui::{Control, Shell};
use tango_window::{Game, LobbyView, PlayView};
use unic_langid::LanguageIdentifier;

#[derive(Default)]
pub(super) struct Fight {
    pub(super) state: tango_lobby::State,
    /// What the link code field holds.
    pub(super) code: String,
    /// The code the fight goes by: typed, or made up here.
    shown_code: Option<String>,
    /// Both builds of the match going, to look at as it goes.
    pub(super) setups: [Option<tango_gamesupport_common_dataview::model::SaveModel>; 2],
    /// What in the opponent's build breaks the rules; and whether its
    /// card lists that, or was put away.
    pub(super) opponent_broken: Vec<String>,
    warnings_open: bool,
}

impl App {
    /// Whether the lobby is up, or coming up.
    pub(super) fn in_lobby(&self) -> bool {
        !matches!(self.fight.state.phase, Phase::Idle) || self.fight.state.handoff_pending()
    }

    /// A link code handed in, from the command line or Discord: it goes in
    /// the field, on the Play screen, with Fight to press.
    pub(crate) fn join(&mut self, code: String) {
        if self.in_lobby() || self.playing.is_some() {
            return;
        }
        self.fight.code = code;
        self.go_to(Screen::Play);
        self.nav.focus(Control::Fight, 0);
        self.show();
    }

    /// Fight: by the link code typed, or by one made up, copied and put in
    /// the field.
    pub(super) fn start_fight(&mut self) {
        if self.in_lobby() || self.playing.is_some() || !self.can_play() {
            return;
        }
        let typed = self.fight.code.trim().to_lowercase();
        let made = typed.is_empty();
        let code = match made {
            true => tango_lobby::randomcode::generate(&self.config.language),
            false => typed,
        };
        let Some(ident) = LinkIdent::parse(&code) else {
            return;
        };
        match ident {
            LinkIdent::Matchmaking(link_code) => {
                let params = MatchmakingParams {
                    link_code,
                    endpoint: self.config.library.matchmaking_url(),
                    use_relay: self.config.host.relay_mode.use_relay(),
                };
                let (cancel, progress) = self.fight.state.begin_matchmaking(&params);
                tango_platform::spawn(tango_lobby::connect(params, cancel, progress));
            }
            // (A page can't listen on a port or reach one: only the
            // matchmaking server's links work there.)
            #[cfg(target_arch = "wasm32")]
            LinkIdent::Direct(_) => {
                log::warn!("direct links aren't available in a browser");
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            LinkIdent::Direct(role) => {
                let (cancel, progress) = self.fight.state.begin_direct(&role);
                tango_platform::spawn(tango_lobby::connect_direct(role, cancel, progress));
            }
        }
        self.fight.shown_code = Some(code.clone());
        self.default_match_type();
        self.fight.state.lobby.blind_setup = self.config.host.last_blind_setup;
        if made {
            self.fight.code = code.clone();
            self.copy_text(code);
        }
        self.follow_connection();
        self.nav.focus(Control::LobbyReady, 0);
        self.show();
    }

    /// Follow what the connection says, into the lobby.
    fn follow_connection(&mut self) {
        let Some(mut news) = self.fight.state.take_incoming() else {
            return;
        };
        let me = self.me.clone();
        let follow = async move {
            while let Some(incoming) = news.next().await {
                with(&me, move |app| app.connection_says(incoming));
            }
        };
        if let Err(e) = slint::spawn_local(follow) {
            log::error!("nothing follows the connection: {e}");
        }
    }

    fn connection_says(&mut self, incoming: Incoming) {
        let was_lobby = matches!(self.fight.state.phase, Phase::Lobby { .. });
        if let Some(Event::MatchReady) = self.fight.state.apply(incoming) {
            self.hand_over();
        }
        if !was_lobby && matches!(self.fight.state.phase, Phase::Lobby { .. }) {
            // (The opponent is here: worth looking up for.)
            use i_slint_backend_winit::{winit::window::UserAttentionType, WinitWindowAccessor};
            self.ui
                .window()
                .with_winit_window(|w| w.request_user_attention(Some(UserAttentionType::Critical)));
        }
        self.reconcile();
        self.show();
        self.leave_failed();
    }

    /// Tell the opponent what this side brings, again if it changed; and
    /// fetch the patch the match needs, if that is all it needs.
    pub(super) fn reconcile(&mut self) {
        self.default_match_type();
        let (library, config) = (&self.library, &self.config);
        let fetch = self.fight.state.reconcile(
            |lobby| local_settings(library, config, lobby),
            |local, remote| library.catalog.compatibility_facts(local, remote),
        );
        if let Some(key) = fetch {
            self.fetch_patch(key);
        }
    }

    fn default_match_type(&mut self) {
        let Some(game) = self.library.selection.game() else {
            return;
        };
        let family = game.family_and_variant().0;
        let remembered = self.config.library.last_match_type_per_family.get(family).copied();
        self.fight
            .state
            .apply_default_match_type(family, game.family.match_types, remembered);
    }

    /// Both sides are ready: the match is made, off the window's thread,
    /// and begun if the lobby still wants it when it is.
    pub(super) fn hand_over(&mut self) {
        let Some((ticket, pre_match)) = self.fight.state.take_pre_match() else {
            self.leave_failed();
            return;
        };
        let work = session::make_fight(
            self.library.catalog.clone(),
            self.config.library.clone(),
            self.config.language.clone(),
            crate::audio::MIX_SAMPLE_RATE,
            self.config.host.frame_delay,
            pre_match,
        );
        self.after(work, move |app, made| {
            let made = made.map_err(|e| format!("{e:#}"));
            let Some(mut parts) = app.fight.state.complete_handoff(ticket, made) else {
                // (Left meanwhile, or it failed.)
                app.show();
                app.leave_failed();
                return;
            };
            app.show_lobby();
            app.fight.setups = std::mem::take(&mut parts.setups);
            app.fight.opponent_broken = std::mem::take(&mut parts.opponent_broken);
            app.fight.warnings_open = false;
            match session::fight(parts, app.audio.as_ref(), app.config.host.frame_delay) {
                Ok(running) => {
                    app.begin(running);
                    app.show_warnings();
                }
                Err(e) => {
                    log::error!("the match didn't start: {e}");
                    let title = t!(&app.config.language, "session-failed");
                    app.tell(title, e.to_string());
                }
            }
        });
    }

    /// The card that warns of the opponent's build.
    pub(super) fn show_warnings(&self) {
        let ui = self.ui.global::<Game>();
        let lines: Vec<slint::SharedString> = self.fight.opponent_broken.iter().map(Into::into).collect();
        ui.set_warnings(std::rc::Rc::new(slint::VecModel::from(lines)).into());
        ui.set_warnings_open(self.fight.warnings_open);
    }

    /// The card's controls: 0 put it away, 1 show or hide its lines.
    pub(super) fn warning(&mut self, kind: i32) {
        match kind {
            0 => self.fight.opponent_broken.clear(),
            _ => self.fight.warnings_open = !self.fight.warnings_open,
        }
        self.show_warnings();
    }

    /// A control of the lobby.
    pub(super) fn activate_lobby(&mut self, id: Control) {
        match id {
            Control::LobbyReady => self.ready(),
            Control::LobbyLeave => self.leave(),
            Control::LobbyRetry => {
                if let Some(compat::Verdict::MissingPatch { name, version }) = self.verdict() {
                    self.fetch_patch((name, version));
                }
            }
            Control::LobbyCopy => {
                if let Some(code) = self.fight.shown_code.clone() {
                    self.copy_text(code);
                }
            }
            Control::LobbyMatchType => self.step_match_type(1),
            Control::LobbyDelay => self.step_frame_delay(1),
            Control::LobbySuggest => {
                if self.fight.state.lobby.latency_counter.latest().is_some() {
                    let median = self.fight.state.lobby.latency_counter.median();
                    self.set_frame_delay(tango_session::pvp::suggest_frame_delay(median));
                }
            }
            Control::LobbyBlind => self.toggle_blind(),
            _ => {}
        }
        self.show();
    }

    /// A step of one of the lobby's settings.
    pub(super) fn step_lobby(&mut self, id: Control, by: i32) {
        match id {
            Control::LobbyMatchType => self.step_match_type(by),
            Control::LobbyDelay => self.step_frame_delay(by),
            Control::LobbyBlind => self.toggle_blind(),
            _ => return,
        }
        self.show();
    }

    /// The save chosen is another, or was edited: if this side was ready, it
    /// was over the save as it was, and is again over it as it is. (Not
    /// ready, if there's none to play now.)
    pub(super) fn ready_again(&mut self) {
        if !matches!(self.fight.state.phase, Phase::Lobby { .. }) || !self.fight.state.local_ready() {
            return;
        }
        if self.can_play() {
            self.commit();
        } else {
            self.fight.state.uncommit();
        }
    }

    /// Ready over the save chosen.
    fn commit(&mut self) {
        let Some(model) = &self.library.model else { return };
        let sram = tango_gamesupport_common_dataview::model::session_sram(model.save.as_ref());
        if let Some(Event::MatchReady) = self.fight.state.commit(sram) {
            self.hand_over();
        }
    }

    fn ready(&mut self) {
        let view = self.fight.state.ready_view();
        if view.match_ready {
            return;
        }
        if view.local_ready {
            self.fight.state.uncommit();
            return;
        }
        if !self.can_play() || self.verdict() != Some(compat::Verdict::Compatible) {
            return;
        }
        self.commit();
    }

    pub(super) fn leave(&mut self) {
        self.fight.state.disconnect();
        self.fight.shown_code = None;
        self.show();
        // (The opponent can leave while the save is being edited.)
        if self.screen == Screen::Play {
            self.nav.focus(Control::Fight, 0);
        }
    }

    /// If the opponent left, there was no reaching them, or their game
    /// can't play this one, the lobby is left too, and why is said.
    pub(super) fn leave_failed(&mut self) {
        let Phase::Failed { error } = &self.fight.state.phase else {
            return;
        };
        log::info!("the lobby ended: {error}");
        let lang = &self.config.language;
        let (title, body) = match error {
            tango_lobby::Error::PeerDisconnected => (t!(lang, "session-results-disconnected"), String::new()),
            tango_lobby::Error::GameMismatch { theirs, missing_rom } => {
                let game = game_name(lang, &theirs.0, theirs.1);
                let mut body = t!(lang, "lobby-game-mismatch-theirs", game = game);
                if *missing_rom {
                    body.push_str("\n\n");
                    body.push_str(&t!(lang, "lobby-compat-missing-rom"));
                }
                (t!(lang, "lobby-game-mismatch"), body)
            }
            error => (t!(lang, "play-status-failed"), failure(lang, error)),
        };
        // (Whatever was being asked or chosen gives way to it.)
        self.close();
        self.leave();
        self.tell(title, body);
    }

    fn verdict(&self) -> Option<compat::Verdict> {
        self.fight
            .state
            .verdict(|local, remote| self.library.catalog.compatibility_facts(local, remote))
    }

    /// The match types the game chosen offers, in order.
    fn match_types(&self) -> Vec<(u8, u8)> {
        let Some(game) = self.library.selection.game() else {
            return vec![];
        };
        let mut out = vec![];
        for (mode, subtypes) in game.family.match_types.iter().enumerate() {
            out.extend((0..*subtypes).map(|subtype| (mode as u8, subtype as u8)));
        }
        out
    }

    fn step_match_type(&mut self, by: i32) {
        if self.lobby_frozen() {
            return;
        }
        let types = self.match_types();
        if types.is_empty() {
            return;
        }
        let at = types
            .iter()
            .position(|t| *t == self.fight.state.lobby.match_type)
            .unwrap_or(0) as i32;
        let chosen = types[(at + by).rem_euclid(types.len() as i32) as usize];
        let family = self.library.selection.game().map(|g| g.family_and_variant().0);
        self.fight.state.pick_match_type(family, chosen);
        if let Some(family) = family {
            self.config
                .library
                .last_match_type_per_family
                .insert(family.to_owned(), chosen);
            self.config.save(&STORAGE);
        }
        self.reconcile();
    }

    fn step_frame_delay(&mut self, by: i32) {
        let delay = self.config.host.frame_delay as i32 + by;
        let delay = delay.clamp(
            tango_session::pvp::MIN_FRAME_DELAY as i32,
            tango_session::pvp::MAX_FRAME_DELAY as i32,
        );
        self.set_frame_delay(delay as u32);
    }

    /// The frame delay: kept, and the match's own if one is on.
    pub(super) fn set_frame_delay(&mut self, delay: u32) {
        self.config.host.frame_delay = tango_session::pvp::clamp_frame_delay(delay);
        self.config.changed("frame_delay");
        self.config.save(&STORAGE);
        if let Some(fight) = self.playing.as_ref().and_then(|p| p.running_fight()) {
            fight.set_frame_delay(self.config.host.frame_delay);
        }
    }

    fn toggle_blind(&mut self) {
        if self.lobby_frozen() {
            return;
        }
        let blind = !self.fight.state.lobby.blind_setup;
        self.fight.state.set_blind_setup(blind);
        self.config.host.last_blind_setup = blind;
        self.config.changed("last_blind_setup");
        self.config.save(&STORAGE);
        self.reconcile();
    }

    /// The lobby's agreed settings can't change: the match is starting.
    fn lobby_frozen(&self) -> bool {
        self.fight.state.terms_held()
    }

    /// The lobby, as the Play screen shows it.
    pub(super) fn show_lobby(&self) {
        let lang = &self.config.language;
        let state = &self.fight.state;
        let on = self.in_lobby();
        let play = self.ui.global::<PlayView>();
        play.set_link_code(self.fight.code.as_str().into());
        play.set_code_hidden(self.config.host.streamer_mode);
        let typed = self.fight.code.trim().to_lowercase();
        play.set_can_fight(self.can_play() && (typed.is_empty() || LinkIdent::parse(&typed).is_some()));
        self.ui.global::<tango_ui::Shell>().set_lobby_up(on);
        let view = self.ui.global::<LobbyView>();
        view.set_on(on);
        if !on {
            view.set_page(0);
        }
        if !on {
            return;
        }
        let phase = &state.phase;
        let lobby = &state.lobby;
        let ready = state.ready_view();
        let here = lobby.remote.is_some() && matches!(phase, Phase::Lobby { .. });
        view.set_here(here);
        let streamer = self.config.host.streamer_mode;
        let code = self.fight.shown_code.clone().unwrap_or_default();
        // (Where it goes is hidden for the stream, as a code is.)
        let direct = match LinkIdent::parse(&code) {
            Some(LinkIdent::Direct(tango_lobby::DirectRole::Host { port })) if !streamer => {
                t!(lang, "lobby-direct-host", port = port.to_string())
            }
            Some(LinkIdent::Direct(tango_lobby::DirectRole::Connect { addr })) if !streamer => {
                t!(lang, "lobby-direct-connect", target = addr)
            }
            Some(LinkIdent::Direct(_)) => t!(lang, "play-status-direct-connecting"),
            _ => String::new(),
        };
        view.set_direct(direct.into());
        view.set_code(if streamer {
            "••••••".into()
        } else {
            code.into()
        });
        let status = match phase {
            // (A failure is said once the lobby is left.)
            Phase::Idle | Phase::Failed { .. } => String::new(),
            Phase::Connecting {
                ident,
                waiting_for_opponent,
            } => match (ident, waiting_for_opponent) {
                (LinkIdent::Direct(_), _) => t!(lang, "play-status-direct-connecting"),
                (_, true) => t!(lang, "play-status-waiting-opponent"),
                (_, false) => t!(lang, "play-status-connecting"),
            },
            Phase::Negotiating { .. } => t!(lang, "play-status-negotiating"),
            Phase::Lobby { .. } if lobby.remote.is_none() => t!(lang, "lobby-handshake"),
            Phase::Lobby { .. } => String::new(),
        };
        view.set_status(status.into());

        let mine = lobby
            .local
            .clone()
            .unwrap_or_else(|| local_settings(&self.library, &self.config, lobby));
        let (game, detail) = describe(lang, &mine);
        view.set_my_name(nickname(lang, &mine.nickname).into());
        view.set_my_game(game.into());
        view.set_my_detail(detail.into());
        view.set_my_ready(ready.local_ready);
        match &lobby.remote {
            Some(theirs) => {
                let (game, detail) = describe(lang, theirs);
                view.set_op_name(nickname(lang, &theirs.nickname).into());
                view.set_op_game(game.into());
                view.set_op_detail(detail.into());
                view.set_op_blind(theirs.blind_setup);
            }
            None => {
                view.set_op_name(t!(lang, "lobby-waiting").into());
                view.set_op_game("".into());
                view.set_op_detail("".into());
                view.set_op_blind(false);
            }
        }
        view.set_op_ready(ready.remote_ready);

        let connection = match (lobby.latency_counter.latest(), lobby.connection_kind) {
            (Some(_), kind) if here => {
                let ms = lobby.latency_counter.median().as_millis() as i64;
                match kind {
                    Some(tango_lobby::ConnectionKind::Direct) => t!(lang, "lobby-latency-direct", ms = ms),
                    Some(tango_lobby::ConnectionKind::Relayed) => t!(lang, "lobby-latency-relayed", ms = ms),
                    None => t!(lang, "lobby-latency", ms = ms),
                }
            }
            _ => String::new(),
        };
        view.set_connection(connection.into());
        let family = mine.game_info.as_ref().map(|g| g.family_and_variant.0.clone());
        let types = self.match_types();
        let (mode, subtype) = lobby.match_type;
        view.set_match_type(match (&family, types.is_empty()) {
            (None, _) => t!(lang, "lobby-pick-game-first").into(),
            (Some(_), true) => t!(lang, "lobby-no-match-types").into(),
            (Some(family), false) => tango_library::game::match_type_name(lang, family, mode, subtype).into(),
        });
        view.set_can_match_type(types.len() > 1 && !self.lobby_frozen());
        view.set_frame_delay(self.config.host.frame_delay as i32);
        view.set_can_suggest(lobby.latency_counter.latest().is_some());
        view.set_blind(lobby.blind_setup);
        view.set_can_blind(!self.lobby_frozen());

        // Ready, and what stands in its way.
        let verdict = self.verdict();
        let (verdict_text, bad) = match &verdict {
            None => (String::new(), false),
            Some(compat::Verdict::Compatible) => (t!(lang, "lobby-compat-ok"), false),
            Some(compat::Verdict::MissingPatch { name, version }) => {
                match self.downloads.get(&(name.clone(), version.clone())) {
                    Some(tango_library::patch::Download::Failed) => (t!(lang, "lobby-compat-patch-failed"), true),
                    Some(running) => match running.percent() {
                        Some(percent) => (
                            t!(lang, "lobby-compat-fetching-patch-progress", percent = percent as i64),
                            false,
                        ),
                        None => (t!(lang, "lobby-compat-fetching-patch"), false),
                    },
                    None => (t!(lang, "lobby-compat-fetching-patch"), false),
                }
            }
            Some(other) => (verdict_name(lang, other), true),
        };
        view.set_verdict(verdict_text.into());
        view.set_verdict_bad(bad);
        view.set_can_retry(matches!(&verdict, Some(compat::Verdict::MissingPatch { name, version })
            if matches!(self.downloads.get(&(name.clone(), version.clone())), Some(tango_library::patch::Download::Failed))));
        let (ready_text, can) = if ready.match_ready {
            (t!(lang, "lobby-match-starting"), false)
        } else if ready.local_ready {
            (t!(lang, "lobby-unready"), true)
        } else {
            let can = verdict == Some(compat::Verdict::Compatible) && self.can_play();
            (t!(lang, "lobby-ready"), can)
        };
        view.set_ready_text(ready_text.to_uppercase().into());
        view.set_can_ready(can);
        view.set_ready_on(ready.local_ready);
    }
}

/// What this side brings to the lobby.
fn local_settings(
    library: &crate::library::Library,
    config: &crate::config::Config,
    lobby: &tango_lobby::LobbyState,
) -> Settings {
    Settings {
        nickname: config.host.nickname.clone().unwrap_or_default(),
        match_type: lobby.match_type,
        game_info: library.selection.game_info(),
        blind_setup: lobby.blind_setup,
    }
}

fn nickname(lang: &LanguageIdentifier, name: &str) -> String {
    match name.trim() {
        "" => t!(lang, "play-opponent"),
        name => name.to_owned(),
    }
}

/// A game a side brings, which may be one this build doesn't know.
fn game_name(lang: &LanguageIdentifier, family: &str, variant: u8) -> String {
    tango_library::game::find_by_family_and_variant(family, variant)
        .map(|g| tango_library::game::short_name(lang, g))
        .unwrap_or_else(|| family.to_owned())
}

/// A side's game, and its patch and match type under it.
fn describe(lang: &LanguageIdentifier, settings: &Settings) -> (String, String) {
    let Some(info) = &settings.game_info else {
        return (t!(lang, "lobby-no-game"), String::new());
    };
    let (family, variant) = &info.family_and_variant;
    let game = game_name(lang, family, *variant);
    let patch = match &info.patch {
        Some(p) => format!("{} v{}", p.name, p.version),
        None => t!(lang, "play-no-patch"),
    };
    let (mode, subtype) = settings.match_type;
    let match_type = tango_library::game::match_type_name(lang, family, mode, subtype);
    (game, format!("{patch}  ·  {match_type}"))
}

fn verdict_name(lang: &LanguageIdentifier, verdict: &compat::Verdict) -> String {
    match verdict {
        compat::Verdict::Compatible => t!(lang, "lobby-compat-ok"),
        compat::Verdict::MissingGame => t!(lang, "lobby-compat-missing-game"),
        compat::Verdict::DifferentGames => t!(lang, "lobby-game-mismatch"),
        compat::Verdict::MissingRom => t!(lang, "lobby-compat-missing-rom"),
        compat::Verdict::MissingPatch { .. } => t!(lang, "lobby-compat-fetching-patch"),
        compat::Verdict::DifferentVersions => t!(lang, "lobby-compat-version-mismatch"),
        compat::Verdict::SimVersionTooOld => t!(lang, "lobby-compat-sim-too-old"),
        compat::Verdict::SimVersionTooNew => t!(lang, "lobby-compat-sim-too-new"),
        compat::Verdict::DifferentMatchTypes => t!(lang, "lobby-compat-match-mismatch"),
    }
}

/// Why a connection failed, said.
fn failure(lang: &LanguageIdentifier, error: &tango_lobby::Error) -> String {
    use tango_lobby::Error as E;
    match error {
        E::SignalingVersionTooOld => t!(lang, "play-status-signaling-version-too-old"),
        E::SignalingVersionTooNew => t!(lang, "play-status-signaling-version-too-new"),
        E::SignalingRejected(reason) => t!(lang, "play-status-signaling-rejected", reason = reason.clone()),
        E::SignalingUnreachable(e) => t!(lang, "play-status-signaling-unreachable", error = e.clone()),
        E::Signaling(e) => t!(lang, "play-status-signaling-failed", error = e.clone()),
        E::PeerConnection(e) => t!(lang, "play-status-peer-connection-failed", error = e.clone()),
        E::NegotiateExpectedHello => t!(lang, "play-status-negotiate-expected-hello"),
        E::NegotiateVersionTooOld => t!(lang, "play-status-negotiate-version-too-old"),
        E::NegotiateVersionTooNew => t!(lang, "play-status-negotiate-version-too-new"),
        E::Negotiate(e) => t!(lang, "play-status-negotiate-failed", error = e.clone()),
        other => other.to_string(),
    }
}

/// How a match ended, for the card after it.
pub(super) struct Results {
    nickname: String,
    disconnected: bool,
    rounds: Vec<Option<BattleOutcome>>,
    /// The match as analyzed, to draw.
    stats: tango_match::analysis::MatchStats,
    duration: std::time::Duration,
    pub(super) replay: Option<std::path::PathBuf>,
}

impl Results {
    /// A match that ran out, or that the opponent left: what it came to.
    /// Leaving it oneself comes to nothing worth a card.
    pub(super) fn of(fight: &tango_session::pvp::PvpSession) -> Option<Results> {
        let disconnected = match (fight.is_completed(), fight.remote_disconnected()) {
            (true, _) => false,
            (false, true) => true,
            (false, false) => return None,
        };
        let stats = fight.stats_snapshot();
        Some(Results {
            nickname: fight.remote_nickname.clone(),
            disconnected,
            rounds: stats.rounds.iter().map(|r| r.outcome.map(|(_, o)| o)).collect(),
            stats,
            duration: fight.match_duration(),
            replay: fight.replay_path.clone(),
        })
    }
}

impl App {
    /// The card after a match: who won, against whom, round by round.
    pub(super) fn show_results(&mut self, results: Results) {
        let lang = &self.config.language;
        let count = |o| results.rounds.iter().filter(|r| **r == Some(o)).count();
        let (wins, losses, draws) = (
            count(BattleOutcome::Win),
            count(BattleOutcome::Loss),
            count(BattleOutcome::Draw),
        );
        let title = if results.disconnected {
            t!(lang, "session-results-disconnected")
        } else if wins + losses + draws == 0 {
            t!(lang, "session-results-no-contest")
        } else if wins > losses {
            t!(lang, "session-results-victory")
        } else if losses > wins {
            t!(lang, "session-results-defeat")
        } else {
            t!(lang, "session-results-draw")
        };
        let secs = results.duration.as_secs();
        let nickname = nickname(lang, &results.nickname);
        let mut body = format!(
            "{} · {}:{:02}",
            t!(lang, "session-results-vs", nickname = nickname.clone()),
            secs / 60,
            secs % 60
        );
        if results.rounds.is_empty() {
            body.push_str("\n\n");
            body.push_str(&t!(lang, "session-results-no-rounds"));
        }
        let shell = self.ui.global::<Shell>();
        shell.set_ask_results(!results.rounds.is_empty());
        shell.set_results_tone(match wins.cmp(&losses) {
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Less => 2,
            std::cmp::Ordering::Equal => 0,
        });
        shell.set_results_wins(wins as i32);
        shell.set_results_losses(losses as i32);
        shell.set_results_them(nickname.into());
        shell.set_results_draws(match draws {
            0 => Default::default(),
            draws => t!(lang, "session-results-draws", count = draws as i64).into(),
        });
        let (chart, max_hp) = crate::chart::rounds(lang, &results.stats, None);
        let drawn = chart.iter().any(|r| !r.you.is_empty() || !r.them.is_empty());
        shell.set_results_chart(build_view::list(if drawn { chart } else { vec![] }));
        shell.set_results_max_hp(format!("{max_hp} HP").into());
        // (Written as the match was let go: in a page's store, on a page.)
        let watchable = results.replay.as_ref().is_some_and(|p| STORAGE.is_file(p));
        shell.set_ask_title(title.into());
        shell.set_ask_body(body.into());
        let (confirm, cancel) = match watchable {
            true => (
                t!(lang, "session-results-watch-replay"),
                t!(lang, "session-results-done"),
            ),
            false => (t!(lang, "session-results-done"), String::new()),
        };
        shell.set_ask_confirm(confirm.into());
        shell.set_ask_cancel(cancel.into());
        shell.set_ask_danger(false);
        shell.set_ask_field(false);
        shell.set_ask_ready(true);
        shell.set_ask_error("".into());
        shell.set_asking(true);
        let replay = results.replay.filter(|_| watchable);
        self.over = Over::Ask(Ask::Results(replay));
        self.nav.open(Part::Dialog, Key::new(Control::DialogConfirm, 0));
        self.show_hints();
    }
}
