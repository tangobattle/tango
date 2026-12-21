//! Discord: what the player is doing, as their profile shows it, and a
//! "Join" accepted there.

use super::App;
use crate::discord;
use crate::session::Kind;
use tango_lobby::Phase;

impl App {
    /// Once a second: the activity Discord shows, and a join accepted there.
    pub(super) fn presence(&mut self) {
        match (&self.playing, self.began_at) {
            (Some(_), None) => self.began_at = Some(std::time::SystemTime::now()),
            (None, Some(_)) => self.began_at = None,
            _ => {}
        }
        // An invitation was accepted: the code it carries is the one to
        // fight by.
        if let Some(code) = self.discord.take_current_join_secret() {
            log::info!("discord: accepted join with link code");
            self.join(code);
        }
        let activity = self.activity();
        self.discord.set_current_activity(Some(activity));
    }

    fn activity(&self) -> discord::activity::Activity {
        let lang = &self.config.language;
        let selection = &self.library.selection;
        let game = selection
            .game()
            .map(|g| discord::make_game_info(g, selection.patch(), lang));
        if let Some(playing) = &self.playing {
            let began = self.began_at.unwrap_or_else(std::time::SystemTime::now);
            return match playing.kind() {
                Kind::Replay => discord::make_base_activity(None),
                Kind::Solo | Kind::Training => discord::make_single_player_activity(began, lang, game),
                Kind::Fight => discord::make_in_progress_activity(began, lang, game),
            };
        }
        match &self.fight.state.phase {
            Phase::Lobby { ident } => discord::make_in_lobby_activity(ident, lang, game),
            Phase::Connecting { ident, .. } | Phase::Negotiating { ident } => {
                discord::make_looking_activity(ident, lang, game)
            }
            Phase::Idle | Phase::Failed { .. } => discord::make_base_activity(game),
        }
    }
}
