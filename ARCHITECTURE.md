# Architecture

Tango is one app over the library, lobby, session drivers, and match
engine, built for a desktop, a phone and a browser. On the first two it owns
threads and native devices. In a browser (the same crate for `wasm32`) it pumps drivers from
the page's event loop and supplies browser storage and audio.

## Dependencies

Arrows point from a consumer to the layer it uses. The frontends also use
the replay renderer, which takes an engine replay configuration and emits
video through `vidja`, which uses the platform's own codecs. The UI's focus
and every widget both apps have are `tayne`'s, which Nettai shares:
`tango-ui` gives it Tango's controls and colors (`ui/tayne`), and passes its
widgets on to the screens and the games beside Tango's own. The library depends on
`tango-net-protocol` only for the wire game info and settings it reads and
builds, and the `compat::Facts` it returns to the app. The app builds the
lobby's `Settings` from `tango-net-protocol` directly and uses
`tango-platform` to start tasks on either host. It never touches
`tango-net`: the lobby and the session drive the transport.

```mermaid
flowchart TD
    App[tango: desktop, phone and browser] --> Library[tango-library]
    App --> Window[tango-window: the window's screens]
    App --> GameUI[per-game UI]
    Window --> GameUI
    Window --> CommonUI
    GameUI --> CommonUI[tango-gamesupport-common-ui: shared save parts]
    CommonUI --> UI[tango-ui: theme, widgets, shell]
    UI --> Tayne[tayne: focus and widgets shared with Nettai]
    CommonUI --> Model
    GameUI --> Model
    App --> Lobby[tango-lobby]
    App --> Session[tango-session]
    App --> Platform[tango-platform]
    App --> Protocol[tango-net-protocol]
    Lobby --> Net[tango-net]
    Session --> Net
    Net --> Protocol
    Net --> Platform
    Lobby --> Platform
    Lobby --> Protocol
    Session --> Platform
    Session --> Match[tango-match]
    Session --> Protocol
    Session --> Replay[tango-replay]
    Library --> Protocol
    Library --> Model[headless save models and validation]
    Library --> Games[per-game registrations]
    Games --> Backends[mgba / melonDS backends]
    Backends --> Match
```

| Layer | Owns | Does not own |
| --- | --- | --- |
| App | Screens, input mapping, host preferences (appearance, window, audio, netplay knobs), devices, scheduling, application effects | Rollback or game-specific binary layouts |
| Library | Game registry, catalogs, shared settings (paths, endpoints, selection memory), selection policy, save-file operations, loadout preparation, stats cache | Emulation and session lifetime |
| Lobby | Connection negotiation, readiness, committed settings/save exchange | Game registry, catalogs, emulation |
| Net / platform | Transport, reconnect, portable spawning and timers | Library, game backends, UI |
| Session | Portable drivers, audio streams, netplay supervision, session controls, priming status, frame-delay rules, multi-screen arrangement geometry | Filesystem, UI toolkit, output devices, desktop worker threads |
| Match | Backend contracts, rollback coordination, telemetry, replay seeking and analysis | Network connections, frontend pacing, storage paths |
| Backend | Console emulation and linked-console operations | Application UI and library scans |
| Per-game support | Registration and game-specific engine hooks | Frontend orchestration |

`tango-gamesupport-common-dataview::model` owns save preparation, staged edits,
ROM overrides, and checksum-correct session snapshots. Per-game `-dataview`
crates own layouts, assets, custom edits, and structured validation findings.
`tango-gamesupport-common-ui` renders these models and words the findings
(`rules.rs`). They stay below the UI so headless consumers have parsing and
emulation without it.

Every game has a `-ui` crate, `tango-gamesupport-<game>-ui`, that shows and
edits its saves. In Rust it implements `tango-gamesupport-common-ui::GameUi`:
which tabs a save has, and, where it has a tab no other game does (Battle
Chip Challenge's program deck, BN4's mod cards, BN5 DS's party), that tab as
an `OwnTab`, which returns plain rows, and its editor page
(`GameUi::own_page`). The tabs that games share (the folder, the NaviCust, the patch cards, the auto battle data) are
in `tango-gamesupport-common-ui`, a module each: how the tab is shown and
copied, and its editor page. The editor asks each tab's page (`edit::Page`)
what its lists show and what a key, a click or a row let go does, and the page answers with edits and
where the focus goes. The app keeps the focus, the keys, the drags and the
save's writing: `app/edit.rs` is the editor around the pages, and
`build_view.rs` passes a save to its game's view. `games.rs` asks each
game's crate in turn whether a save is its game's.

The editor pages of the folder, the patch cards, the auto battle data, the
NaviCust, a party and the navi are ones Tango shares with Nettai, from tayne's
`tayne-battlenetwork`: their markup (`@tayne-battlenetwork/folder.slint`,
`patch-cards.slint`, `auto-battle.slint`, `navicust.slint`, `party.slint`,
`navi.slint`), and the NaviCust's shapes and pointer in Rust. Each tab's
`edit.rs` (or, for one that is only edited, `party.rs` and `navi.rs`) fills its page's global (`FolderView` and so on) from the save and
answers its controls. BN4's mod cards, which go in slots, are edited on the
patch cards' page too, and BN5 DS's party on the party's: their crates say what
they are (`cards::edit::Cards`, `party::Party`). Battle Chip Challenge's
program deck is edited on the folder's parts (`FolderView`, its library and its
rows) with its cards on the game's board; a phone has the folder's page. The pages' colors, layout and
words are the app's, in `tango-ui/ui/tayne/battlenetwork.slint`.

In Slint, each game's crate has a library (`ui/lib.slint`) that exports a
`SaveView` and a `SaveEdit`: the game's build view and editor, made of the
parts in `tango-gamesupport-common-ui`'s library (the head, the shared pages,
the surfaces a game puts its pages on) and its own pages (`-bcc-ui`'s
`deck.slint`, `-bn5ds-ui`'s `party.slint`). Under them, `tango-ui` has the
theme, the widgets and the shell, and knows no game; above them,
`tango-window` has the screens. Each library is built on its own (Slint's
module builds, still experimental there): its crate builds it under the
crate's own name, `@tango_ui`, `@tango_gamesupport_common_ui` or
`@tango_gamesupport_<game>_ui`, and names it in its `links`, and the crates
above import it by that name and share its types and globals rather than
make their own. Slint takes a type for a library's own only from the imports
of the file it builds from, so each `ui/lib.slint` imports each library it
draws on. It makes Rust of the last component a library exports and of no
other (the crates above build theirs from the markup), so each ends with an
empty one.

`tango-window` shows a save with its game's `SaveView` and `SaveEdit`,
chosen by the game's key (`GameUi::key`, the crate's name), around which it
has only what every save has: the streamer mode cover, and under the editor
what was said, Save and Cancel. The app's `gamesupport-*` flags turn on its
optional dependencies on the games' `-ui` crates; its `build.rs` finds them
by what Cargo hands it (each game's build says it is one) and writes
`games.slint`, which has each one's view and editor, and the file the window
is built from, which imports every library.

## Game registration and features

`tango-library/src/game.rs` contains the one registration list. Each entry
names its core families. `FAMILIES`, `GAMES`, lookup, and localization derive
from that list. The app's `gamesupport-*` flags forward to the library's, and
bring in the game's `-ui` crate, in the app and in the window; the desktop and
browser builds take the same flags.

## The app

`lib.rs` is the app (`main.rs` only calls it: Android loads the library as it
is). It opens the window (`open`): the Slint `AppWindow` from `tango-window`,
the theme, `app::App`, the winit event hook that hands keys to the app
before Slint sees them, and the pads' poll timer. On a desktop it first
decides whether this process is the crash supervisor:
`platform/crash/supervisor.rs` owns log rotation and the out-of-process
minidump server, and `platform/crash/client.rs` installs the child's panic
hook and native crash handler, which does no allocation or stderr I/O. In a
browser, `main` reads the page's files in and starts the same window in the
page's canvas. On a phone, `phone/mod.rs` starts it and follows the app going to
the background and back; `phone/ios.rs` and `phone/android.rs` (with the Kotlin in
`android/kotlin`) are the system's side of it: the pickers, the share sheet, the
clipboard, the safe area and the keyboard on the screen. `build.rs` names the
hosts: `cfg(desktop)`, `cfg(phone)`, and `target_arch = "wasm32"` for a page.

`App` (`app/mod.rs`) is what is on the screen and what a key, a click or a
finished piece of work changes. The UI never decides anything: its globals
(`PlayView`, `EditView`, `Nav` and the rest that `app.slint` exports) are set from
Rust, and its callbacks come back as `activate`, `edited` and the like.
`nav.rs` is the focus engine that makes every screen drivable by a keyboard
or a pad. Work that would hold the window up goes through `App::after`
(tokio on a desktop, the page's loop in a browser) and lands back on the
window's thread; `host.rs` says once for every host how to run blocking
work (and long work in turns, which a page fits between its own), open a
link, reveal a file, and reach the clipboard.

| Task | Implementation |
| --- | --- |
| Play screen, selection, saves, single-player/training launch | `app/mod.rs` |
| Save editing: the editor around the tabs' pages, the navi, Save and Cancel | `app/edit.rs` |
| A shared tab, shown, copied and edited (folder, NaviCust, patch cards, auto battle data) | `tango-gamesupport-common-ui/src/<tab>/` |
| A running game or replay: frames, keys, the pause menu | `app/running.rs`, `app/scrub.rs` |
| Fighting: link codes, the lobby, the link panel | `app/fight.rs`, `app/link.rs` |
| Replays screen, queue, video export | `app/replays.rs` |
| The analysis behind a replay's HP chart | `app/analysis.rs` |
| Patches screen, index and downloads | `app/patches.rs` |
| Settings and the first run | `app/settings.rs`, `app/welcome.rs` |
| Startup update check, download, and install (desktop, Android) | `app/update.rs`, over the `kickup` crate |
| Discord presence (desktop) | `discord.rs`, `app/presence.rs` |
| Files brought into a page or a phone's app | `app/files.rs` |
| Sessions and their threads or the page's pump | `session.rs`, `web/pump.rs` |
| The on-screen pad on a phone or a tablet | `pad.rs`; in a browser, `web/pad.rs` |

`tango_library::config::Config` holds only what the library reads: the data
and cache paths, the matchmaking and patch endpoints, and the selection
memory (last game and family, save per family, patch per save, match type per
family, favorite patches). `tango/src/config.rs` owns every other setting,
including nickname, language, and frame delay (clamped on load), and
`flatten`s the library struct into it. `config.json` stays one flat object with the
keys the single-struct config wrote; tests there pin its key set and round trip.

What a pick does, and every save-file rule, is library code (see
[Loadout preparation](#loadout-preparation)); the app holds only what is
chosen and shown.

## Session ownership

1. `session.rs` resolves ROMs, saves, and patches, constructs a portable
   session, and starts it: on a desktop on threads of its own, paced by
   deadlines; in a browser on the page's pump (`web/pump.rs`), advanced by
   animation frames and a worker's heartbeat.
2. A fight is made off the window's thread as the lobby hands it over
   (`make_fight`) and begun only if the lobby still wants it; the lobby
   stays visible meanwhile.
3. `App::begin` (`app/running.rs`) ends the old game, binds the sound,
   and shows the game screen.
4. `Running` owns the session, the sound's binding, the save backup, and
   the threads. On drop it requests close, flushes the save, releases the
   sound, drops the session to cancel drivers, and joins the threads (in a
   browser it stops the pump and winds the driver down).

`app/running.rs` holds the controls: what a key, a pad or the pause menu
does to the live session, the PvP setup drawers, and placing the pictures.
`app/scrub.rs` is the replay bar by the pointer, `app/link.rs` the link
panel, and `session.rs`'s `Presentation` lays a frame out (two screens as
the settings arrange them, through the chosen filter). The app persists
what the session changed (frame delay, drawer widths, opponent view,
custom-screen speedup) as it changes.

`tango-match::screens::Arrangement` is the one geometry for presenting a
multi-screen composition: the app maps its DS stacking and primary
screen settings onto it, re-packs frames and places the stylus area
through it. The video exporter
stacks each seat through the same `Arrangement::STACKED`, in place.

A playback session that should double as its replay's analysis is built with
`want_stats`; the prefetch worker reports the fold through its own
`PrefetchStatsFeed` channel. Single-player, training, and replay share the
session crate's `local::Pacing` speed dial (replay layers its transport
preset and custom-screen speedup on top), and training and replay share its
`local::Surfaces` display. Every session derives its native frame rate from
its game.

Single-player save write-back is decided by
`tango-session::singleplayer::SaveWriteback`: it refuses a cart image that
does not parse as a save, keeps the file's tail, and skips unchanged images.
Each host schedules the checks and performs the write.

That same teardown handles an abandoned lobby handoff, an error after only
some replay workers started, replacement, explicit close, and application
state destruction. A pending launch never binds the output device.
Post-match results survive session close so watching their replay can return
to the results screen.

In a browser, `web/storage.rs` keeps the files in IndexedDB with a copy in
memory (so `Storage` stays synchronous), and `web/pump.rs` holds the one
running driver. The settings,
saves and replays go through the same `Storage` as on a desktop; a fight's
replay is kept in memory and written whole as the match lets it go.
Pending match builds carry the lobby's handoff ticket, so a disconnect
cannot install an abandoned match, on any host.

## Netplay

`tango-lobby` depends on `tango-net` and `tango-platform`, independently of
library catalogs and emulator backends. Hosts resolve compatibility facts
(ROM availability, patch availability, compatibility tags) with
`tango-library::Catalog::compatibility_facts`. The fact type,
`tango-net-protocol::compat::Facts`, sits below both crates, so the library
returns it and the lobby consumes it unchanged.

After every lobby report and every local change, the app calls
`State::reconcile`, passing its Settings builder and fact resolver. It
resends Settings with deduplication, withdraws readiness when the verdict is
not Compatible, and returns any patch the host should fetch.
`State::apply_default_match_type` and `State::pick_match_type` hold the
match-type policy. Hosts supply the per-family memory from the config's
`last_match_type_per_family` and record each pick there.

`tango_lobby::LinkIdent::parse` turns what the user typed into a
matchmaking code or a `/host`/`/connect` direct role.
`tango-net::open_channels` performs every bring-up: signaling rendezvous or
direct host/connect, channel bundling (including which side offered, and
whether ICE settled on a relay), and version negotiation. It is used by
the lobby's `connect`/`connect_direct` and by `Link::reconnect`. Its typed
`ConnectError` maps into `tango_lobby::Error`, a thiserror enum whose variants
name each failure. Hosts map them to localized text; variants without their
own text use their `Display` in the generic failure template.

A ready handshake yields `tango-net::handoff::PreMatchData`: cloneable
`MatchTerms` plus separately owned live `LinkParts`. `State::take_pre_match`
hands it over with a `HandoffTicket`, and the host settles its session build
with `State::complete_handoff`: a build for a lobby the user has since left
is dropped, a failure parks in the lobby's status line, and a success clears
the lobby for the match. Preparation consumes the
committed settings and saves; it does not need a network connection. Hosts
build each `tango-session::pvp::Seat` (game, patched ROM, SRAM image) from
the library's `ResolvedLoadout`, whose `match_sram` is the parsed save dumped
in the game's own layout; the session never parses a save.
`tango-session::pvp::PvpSession::new` attaches the prepared seats to the
live link.
Disable the session crate's default `netplay` feature for offline drivers.

- `pvp/driver.rs` boots the pair, advances rollback, publishes frames,
  records confirmed inputs, and finalizes the recording.
- `pvp/supervisor.rs` receives network input, watches the connection,
  reconnects, and announces orderly shutdown.
- `pvp/recording.rs` builds metadata and opens the host's replay store.
- `pvp/mod.rs` exposes controls, status, and shared state.

`tango-session::Priming` (from `dyn Session::priming`) reports where a
session stands on its priming walk, for the app's notice.
`pvp::clamp_frame_delay` and `pvp::initial_frame_delay` are the frame-delay rules.

The host must call `Drive::finish` when a driver ends, so recordings receive
their final marker. The desktop's runtime loop and browser pump do this.
Completed match stats go to an optional host-supplied `StatsSink`. Replay
analysis returns stats to its host too. `tango-library::stats` handles cache
paths, encoding, and atomic writes through `Storage`; sessions never open
cache files. The desktop supplies both recording and stats adapters.

Simulation details and invariants are in
[the match-engine guide](tango-match/ARCHITECTURE.md).

## Loadout preparation

`tango-library::Catalog` bundles the ROM, save, patch, and replay scanners.
The app rescans through it (`Catalog::list`, then `rescan`, `rescan_library`,
or `rescan_replays`), and build preparation inputs with `Catalog::resolver`,
`Catalog::open_replay`, and `Catalog::compatibility_facts` rather than
assembling them by hand.

`tango-library::loadout::Selection` is the one selection policy. It holds the
family, game, save, and patch overlay, and changes only through its pick
methods, which keep them consistent with each other and the catalog. It
restores from and persists to the config's per-family save memory and
per-save patch memory. The desktop's pickers and the browser's library screen
both drive it; the browser additionally calls `reconcile` after rescans.

`tango-library::save` owns save-file operations over `Storage`: template
lookup (patch templates override bundled ones), creation, duplication,
renaming, deletion, name sanitizing and disambiguation, and game detection.
The app only formats labels.

The app uses `tango-library::loadout::Resolver` for single-player, training,
and live matches, and for save-editor previews. It resolves the exact game and patch, parses either the
saved file or an explicitly supplied snapshot, derives patched assets, and
returns structured validation findings without creating an editor or emulator.
Match preparation checks both committed simulation versions. A missing patch
fails the launch rather than silently running the clean ROM. Scanner guards
are released before patch I/O and asset preparation.

`Resolver::preview` prepares a save for the editor best-effort: a patch that
fails to apply previews the clean ROM instead. `Resolver::preview_replay_seat`
does the same for one seat of a recording, after checking its simulation
version. The desktop's `selection.rs` only attaches the editor.

The editor's mutable save is separate from its session snapshot. Snapshotting
repairs checksums on a clone and never writes a save file. UI warning formatters
consume headless findings; they do not decide legality.

## Replay preparation

A replay stores inputs, so viewing, analyzing, or exporting it runs the game
again. Every consumer opens one with `tango-library::Catalog::open_replay`
(`replays::open`), which reads and decodes it through `Storage`, then
resolves its ROMs with `replays::resolve_roms` to:

1. Resolve both recorded seats against the game registry.
2. Check each recorded simulation version against its backend.
3. Load the clean scanned ROM and apply the exact recorded patch version.
4. Return games and ROM bytes in absolute player order.

The recording's local-player index changes perspective, never seat order.
`tango-session::replay::EngineReplay` then validates the recording and builds
the engine configuration that playback, analysis, and export share.
Missing patches and incompatible simulations fail before emulation starts.
`rom::load` is also used for ordinary session launches. It releases the
scanner lock before patch I/O and leaves the clean cached ROM unchanged.

Storage and HTTP go through the library traits. Native adapters use the
filesystem and reqwest; the browser supplies an IndexedDB-backed memory
image and fetch. Save-editor previews (`Resolver::preview`) can intentionally
recover from a missing patch; simulation input preparation cannot.

## Boundary checks

`tools/check_workspace.py --resolved` checks the allowed direct crate edges
of every shared layer and the resolved headless Cargo graphs. It also rejects direct filesystem persistence in
session code and thread-local core state in the browser. CI exercises offline
sessions, the standalone lobby/transport, and headless save preparation.
