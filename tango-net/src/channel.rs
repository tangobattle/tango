//! WebRTC data channels ([`deacy`]'s): their specs, and the adapters that turn
//! a connection's two into transport-agnostic `Sender` / `Receiver` pairs — the
//! control plane's typed-`Packet` transport and the data plane's raw-bytes one.
//!
//! Single source of truth for the two channels every netplay transport brings
//! up:
//!
//! * the **reliable, ordered** control/lobby channel (stream 0) carrying the
//!   [`tango_net_protocol::control`] `Packet` stream, and
//! * the **unreliable, unordered** in-match channel (stream 1) carrying the
//!   live match's [`super::data`] `wire` datagrams.
//!
//! Both the matchmaking path (via [`tango_signaling`], which takes these specs
//! and creates the channels up front) and the signaling-free direct path
//! ([`super::direct_rtc`]) create exactly these. The labels, stream ids, and
//! reliability live here and nowhere else so the two peers can't drift out of
//! agreement.
//!
//! All channels are *negotiated* (pre-agreed stream ids, no in-band DCEP), so
//! both sides just create them with matching ids — no DCEP open handshake.

use super::{control, data, PacketSink, PacketStream};
use std::sync::{Arc, Mutex};

/// A live connection to the peer. Dropping it closes it, which the peer hears
/// at once.
pub struct PeerConnection(Arc<Mutex<deacy::PeerConnection>>);

impl PeerConnection {
    /// Whether the connection runs through a TURN relay, either end's, or
    /// `None` when there is no telling (in a browser). The signaling-free
    /// direct path knows no relays, so it is never relayed.
    pub fn relayed(&self) -> Option<bool> {
        self.0.lock().unwrap().relayed()
    }
}

impl Drop for PeerConnection {
    fn drop(&mut self) {
        // (The channels' halves hold the connection too.)
        self.0.lock().unwrap().close();
    }
}

/// The two netplay channels (reliable control + unreliable in-match) plus the
/// peer connection that owns them, as one bundle. Produced by every transport's
/// bring-up *and* rebuild: the signaling-free [`super::direct_rtc`]
/// `host`/`connect`, and the matchmaking / reconnect paths. The caller keeps
/// `peer_conn` alive for the channels' lifetime.
pub struct Channels {
    /// Reliable, ordered — the control/lobby `Packet` protocol.
    pub control: (control::Sender, control::Receiver),
    /// Unreliable, unordered — the in-match `data::wire` datagrams.
    pub in_match: (data::Sender, data::Receiver),
    pub peer_conn: PeerConnection,
    /// Whether this side is the "offer side" for symmetry-breaking
    /// purposes: it wrote the SDP offer on the matchmaking path, or it's
    /// the host on the direct link.
    pub is_offerer: bool,
    /// This connection's two DTLS certificate fingerprints (raw SHA-256 bytes),
    /// parsed from the offer/answer SDP, used to seed the matchmaking reconnect
    /// `session_id` (see `netplay::derive_reconnect_session_id`). Empty on a
    /// transport that doesn't surface them — the direct path exchanges no
    /// descriptions, and so knows no fingerprints.
    pub local_dtls_fingerprint: Vec<u8>,
    pub peer_dtls_fingerprint: Vec<u8>,
}

impl Channels {
    /// Build the bundle from a freshly-connected matchmaking session. The
    /// initial connect and a mid-match reconnect both funnel through here, so
    /// they bundle a matchmaking connection identically.
    pub fn from_signaling(connected: tango_signaling::Connected) -> Self {
        let [control, in_match] = <[_; 2]>::try_from(connected.channels).expect("as many channels as were asked for");
        Self {
            local_dtls_fingerprint: connected.local_dtls_fingerprint,
            peer_dtls_fingerprint: connected.peer_dtls_fingerprint,
            ..Self::new(
                connected.peer_conn,
                [control, in_match],
                connected.early_events,
                connected.is_offerer,
            )
        }
    }

    /// The bundle of `peer_conn`'s two channels ([`control_channel`],
    /// [`in_match_channel`]), and the task that hands what the connection says
    /// to each. `early` is what it has said already.
    pub(crate) fn new(
        peer_conn: deacy::PeerConnection,
        [control, in_match]: [deacy::ChannelId; 2],
        early: Vec<deacy::Event>,
        is_offerer: bool,
    ) -> Self {
        let peer_conn = Arc::new(Mutex::new(peer_conn));
        let (control_inlet, control_sink, control_stream) = pipe(&peer_conn, control);
        let (in_match_inlet, in_match_sink, in_match_stream) = pipe(&peer_conn, in_match);
        crate::platform::spawn(pump(peer_conn.clone(), vec![control_inlet, in_match_inlet], early));
        Self {
            control: (
                control::Sender::new(control_sink),
                control::Receiver::new(control_stream),
            ),
            in_match: (data::Sender::new(in_match_sink), data::Receiver::new(in_match_stream)),
            peer_conn: PeerConnection(peer_conn),
            is_offerer,
            local_dtls_fingerprint: Vec::new(),
            peer_dtls_fingerprint: Vec::new(),
        }
    }
}

impl std::fmt::Debug for Channels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Channels { .. }")
    }
}

/// Label + options for the reliable control channel, as a
/// [`tango_signaling::ChannelSpec`]. The identity (label + negotiated stream
/// id) is protocol-visible and lives in the shared crate.
pub fn control_channel() -> tango_signaling::ChannelSpec {
    (
        tango_net_protocol::channel_spec::CONTROL_LABEL,
        deacy::ChannelOptions {
            stream: tango_net_protocol::channel_spec::CONTROL_STREAM_ID,
            ordered: true,
            max_retransmits: None,
        },
    )
}

/// Label + options for the unreliable in-match channel. Mirror of
/// [`control_channel`]: both are created together, before the connection is up.
pub fn in_match_channel() -> tango_signaling::ChannelSpec {
    (
        tango_net_protocol::channel_spec::IN_MATCH_LABEL,
        deacy::ChannelOptions {
            stream: tango_net_protocol::channel_spec::IN_MATCH_STREAM_ID,
            ordered: false,
            max_retransmits: Some(0),
        },
    )
}

// --- a connection's channels <-> Sender/Receiver --------------------------

/// Where [`pump`] puts what a channel gets. Dropped once the channel is
/// closed, which ends both of its halves.
struct Inlet {
    channel: deacy::ChannelId,
    open: tokio::sync::watch::Sender<bool>,
    messages: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
}

/// A channel's two halves, in the shared [`PacketSink`] / [`PacketStream`]
/// byte-pipe shape both planes' transports build on, and what feeds them.
fn pipe(
    peer_conn: &Arc<Mutex<deacy::PeerConnection>>,
    channel: deacy::ChannelId,
) -> (Inlet, Box<dyn PacketSink>, Box<dyn PacketStream>) {
    let (open, is_open) = tokio::sync::watch::channel(false);
    let (messages, received) = tokio::sync::mpsc::unbounded_channel();
    (
        Inlet {
            channel,
            open,
            messages,
        },
        Box::new(Sink {
            peer_conn: peer_conn.clone(),
            channel,
            open: is_open,
        }),
        Box::new(Stream(received)),
    )
}

/// Hand what the connection says to the channels it says it of, until it (or
/// each channel) is closed.
async fn pump(peer_conn: Arc<Mutex<deacy::PeerConnection>>, mut inlets: Vec<Inlet>, early: Vec<deacy::Event>) {
    let mut early = early.into_iter();
    while !inlets.is_empty() {
        let event = match early.next() {
            Some(event) => Some(event),
            // (Locked for a look at a time: the halves send meanwhile.)
            None => std::future::poll_fn(|cx| peer_conn.lock().unwrap().poll_event(cx)).await,
        };
        match event {
            Some(deacy::Event::Open(channel)) => {
                if let Some(inlet) = inlets.iter().find(|i| i.channel == channel) {
                    inlet.open.send_replace(true);
                }
            }
            Some(deacy::Event::Message(channel, message)) => {
                if let Some(inlet) = inlets.iter().find(|i| i.channel == channel) {
                    // (The half that would read it may be gone.)
                    let _ = inlet.messages.send(message);
                }
            }
            Some(deacy::Event::Closed(channel)) => inlets.retain(|i| i.channel != channel),
            Some(deacy::Event::State(state)) => {
                log::info!("pvp peer connection state: {state:?}");
                if matches!(state, deacy::State::Failed | deacy::State::Closed) {
                    return;
                }
            }
            Some(deacy::Event::Description(_) | deacy::Event::Candidate(_)) => {}
            None => return,
        }
    }
}

struct Sink {
    peer_conn: Arc<Mutex<deacy::PeerConnection>>,
    channel: deacy::ChannelId,
    open: tokio::sync::watch::Receiver<bool>,
}

// A browser's channels aren't `Send`, so neither are the futures
// that touch them; see [`crate::platform`].
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
impl PacketSink for Sink {
    async fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        // (The first waits for the channel to open.)
        self.open
            .wait_for(|open| *open)
            .await
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::BrokenPipe, "the channel closed"))?;
        self.peer_conn
            .lock()
            .unwrap()
            .send(self.channel, bytes)
            .map_err(std::io::Error::other)
    }
}

struct Stream(tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>);

#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
impl PacketStream for Stream {
    async fn recv(&mut self) -> std::io::Result<Vec<u8>> {
        self.0
            .recv()
            .await
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "the channel closed"))
    }
}
