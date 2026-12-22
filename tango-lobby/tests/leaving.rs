//! Two lobbies on this computer, over the direct link: when one side goes,
//! however it goes, the other hears of it.

use futures::StreamExt as _;
use std::time::Duration;
use tango_lobby::{connect_direct, DirectRole, Error, Phase, State};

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
