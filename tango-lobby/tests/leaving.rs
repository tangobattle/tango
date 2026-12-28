//! Two lobbies on this computer, over the direct link: when one side goes,
//! however it goes, the other hears of it.

use futures::StreamExt as _;
use std::time::Duration;
use tango_lobby::compat::Facts;
use tango_lobby::{connect_direct, DirectRole, Error, Phase, State};
use tango_net_protocol::control::{GameInfo, Settings};

/// Longer than anyone waits here, but for a connection gone quiet: that one
/// is given up on after 30 seconds, which isn't hearing that it closed.
const SOON: Duration = Duration::from_secs(10);

/// One side: its lobby, and what its connection says.
struct Side {
    state: State,
    news: futures::channel::mpsc::UnboundedReceiver<tango_lobby::Incoming>,
}

impl Side {
    fn start(role: DirectRole) -> Side {
        let mut state = State::new();
        let (cancel, progress) = state.begin_direct(&role);
        tokio::spawn(connect_direct(role, cancel, progress));
        let news = state.take_incoming().unwrap();
        Side { state, news }
    }

    /// Follow the connection until `there`.
    async fn until(&mut self, there: impl Fn(&Phase) -> bool) {
        tokio::time::timeout(SOON, async {
            while !there(&self.state.phase) {
                let incoming = self.news.next().await.expect("the connection says no more");
                self.state.apply(incoming);
            }
        })
        .await
        .unwrap_or_else(|_| panic!("still {:?}", self.state.phase));
    }
}

/// A lobby's two sides, both in it.
async fn meet(port: u16) -> [Side; 2] {
    let mut host = Side::start(DirectRole::Host { port });
    let mut guest = Side::start(DirectRole::Connect {
        addr: format!("127.0.0.1:{port}"),
    });
    let in_lobby = |phase: &Phase| matches!(phase, Phase::Lobby { .. });
    tokio::join!(host.until(in_lobby), guest.until(in_lobby));
    [host, guest]
}

fn opponent_left(phase: &Phase) -> bool {
    matches!(
        phase,
        Phase::Failed {
            error: Error::PeerDisconnected
        }
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn leaving_is_heard() {
    let [mut host, mut guest] = meet(24731).await;
    guest.state.disconnect();
    host.until(opponent_left).await;
    assert!(host.state.lobby.remote.is_none());
}

/// The app quitting drops its state as it is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quitting_is_heard() {
    let [host, mut guest] = meet(24732).await;
    drop(host.state);
    guest.until(opponent_left).await;
}

/// Nothing of the lobby is left running once its state is gone: the
/// runtime ends, which it can't while a task of it won't wait.
#[test]
fn quitting_ends_the_lobby() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let sides = runtime.block_on(meet(24733));
    drop(sides);
    let (done, ended) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // (Time for the lobbies to see that they are over, and spin if they do.)
        std::thread::sleep(Duration::from_millis(300));
        drop(runtime);
        let _ = done.send(());
    });
    ended.recv_timeout(SOON).expect("the lobby is still running");
}

fn playing(family: &str) -> Settings {
    Settings {
        nickname: String::new(),
        match_type: (0, 0),
        blind_setup: false,
        game_info: Some(GameInfo {
            family_and_variant: (family.into(), 0),
            patch: None,
            sim_version: tango_net_protocol::SimVersion::new("0.1.0", "0.1.0"),
        }),
    }
}

/// Bring a game of `family` to the lobby until it ends over the games: the
/// other side's family.
async fn mismatch(side: &mut Side, family: &str) -> String {
    tokio::time::timeout(SOON, async {
        loop {
            side.state.reconcile(
                |_| playing(family),
                |_, _| Facts {
                    remote_rom_available: true,
                    matching_tags: false,
                    missing_patch: None,
                },
            );
            match &side.state.phase {
                Phase::Failed {
                    error: Error::GameMismatch { theirs, .. },
                } => return theirs.0.clone(),
                Phase::Lobby { .. } => {}
                other => panic!("{other:?}"),
            }
            let incoming = side.news.next().await.expect("the connection says no more");
            side.state.apply(incoming);
        }
    })
    .await
    .expect("still in the lobby")
}

/// Two sides with different games: each leaves at once, and each knows it
/// was over the games and what the other's was.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn different_games_part_and_both_know_why() {
    let [mut host, mut guest] = meet(24734).await;
    let (hosts, guests) = tokio::join!(mismatch(&mut host, "one"), mismatch(&mut guest, "two"));
    assert_eq!((hosts.as_str(), guests.as_str()), ("two", "one"));
}

/// The side that finds the mismatch may not have said yet what it brings:
/// the other is still told before the connection closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mismatch_found_first_is_still_told() {
    let [mut host, mut guest] = meet(24735).await;
    guest.state.send_local_settings(playing("two"));
    tokio::time::timeout(SOON, async {
        while host.state.lobby.remote.is_none() {
            let incoming = host.news.next().await.unwrap();
            host.state.apply(incoming);
        }
    })
    .await
    .unwrap();
    assert_eq!(mismatch(&mut host, "one").await, "two");
    // (Gone at once here, whatever the connection still has to do.)
    host.state.disconnect();
    assert_eq!(mismatch(&mut guest, "two").await, "one");
}

/// Ready up on both sides while one keeps saving its save again and then
/// blinds its setup: they start together, over the same saves, or not yet.
/// And a side slow to leave the lobby still hears that the other is primed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn both_start_whatever_changes_while_they_ready_up() {
    use tango_lobby::Event;
    let [mut host, mut guest] = meet(24736).await;
    // (Large enough to take many packets, and not to compress.)
    let save = |seed: u64| -> Vec<u8> {
        let mut x = seed;
        let mut next = || {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 56) as u8
        };
        (0..300_000).map(|_| next()).collect()
    };
    let bring = |state: &mut State| {
        let blind_setup = state.lobby.blind_setup;
        state.send_local_settings(Settings {
            blind_setup,
            ..playing("one")
        });
    };
    bring(&mut host.state);
    bring(&mut guest.state);
    let guests = save(100);
    guest.state.commit(guests.clone());
    let mut hosts = vec![];
    for seed in 1..6 {
        hosts = save(seed);
        host.state.commit(hosts.clone());
        // (Some of what the other says gets here in between.)
        for _ in 0..seed {
            if let Ok(Some(incoming)) = tokio::time::timeout(Duration::from_millis(5), host.news.next()).await {
                assert!(host.state.apply(incoming).is_none());
            }
        }
    }
    host.state.set_blind_setup(true);
    bring(&mut host.state);

    let (mut host_ready, mut guest_ready) = (false, false);
    tokio::time::timeout(SOON, async {
        while !(host_ready && guest_ready) {
            tokio::select! {
                Some(incoming) = host.news.next(), if !host_ready => {
                    host_ready = matches!(host.state.apply(incoming), Some(Event::MatchReady));
                }
                Some(incoming) = guest.news.next(), if !guest_ready => {
                    guest_ready = matches!(guest.state.apply(incoming), Some(Event::MatchReady));
                    // (Blinded: the guest is asked to be ready again.)
                    if !guest.state.local_ready() {
                        guest_ready = matches!(guest.state.commit(guests.clone()), Some(Event::MatchReady));
                    }
                }
            }
            for side in [&host, &guest] {
                assert!(
                    matches!(side.state.phase, Phase::Lobby { .. }),
                    "{:?}",
                    side.state.phase
                );
            }
        }
    })
    .await
    .expect("not both started");

    // The guest is in the match, and primed, before the host has left the lobby.
    let (_, theirs) = guest.state.take_pre_match().unwrap();
    theirs
        .link_parts
        .control_sender
        .lock()
        .await
        .send_primed()
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    let (_, ours) = host.state.take_pre_match().unwrap();
    assert_eq!(ours.terms.rng_seed, theirs.terms.rng_seed);
    assert!(ours.terms.local_save_data == hosts && theirs.terms.remote_save_data == hosts);
    assert!(ours.terms.remote_save_data == guests && theirs.terms.local_save_data == guests);
    assert!(theirs.terms.remote_settings.blind_setup);
    let released = ours.link_parts.control_receiver_rx.await.unwrap();
    assert!(released.peer_primed);
}
