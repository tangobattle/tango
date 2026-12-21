# Working on Tango

## Checks

Run these from the repository root. Python 3.11+ is needed only for the
workspace convention check. Use the checked-in `Cargo.lock`; avoid
updating dependencies as part of unrelated changes.

```sh
python3 tools/check_workspace.py --resolved
cargo fmt --all -- --check
cargo check --locked --bin tango --all-features
```

The portable core can be tested without native library adapters or a ROM:

```sh
cargo test --locked --no-default-features \
  -p tango-library -p tango-match -p tango-net-protocol \
  -p tango-replay -p tango-gamesupport-common-dataview -p tango-i18n
cargo test --locked --no-default-features --lib -p tango-session
cargo test --locked --lib -p tango-lobby -p tango-net
```

Exercise the real filesystem/HTTP patch adapter, a registered game, and
the session drivers together:

```sh
cargo test --locked --lib -p tango-library \
  --features tango-library/gamesupport-bn6 -p tango-session
```

For wider native coverage, including every game, use:

```sh
cargo test --locked --workspace --all-features --lib
cargo test --locked --bin tango --all-features
```

Patch integration tests start a local HTTP server and use temporary
directories. Only tests that require BN6's registry entries are gated by
`gamesupport-bn6`; native adapter tests are gated by `native`. The browser
build of `tango` is checked separately using its documented nightly
toolchain (`tango/web/README.md`).

The `checks` workflow runs formatting, workspace conventions, an unused
dependency audit (`cargo machete`), and the portable/native test suites for pull requests and pushes to `main`.
The `ci` workflow builds platform checks on `main` to warm release caches.
`release` packages native tags; `web` builds `tango` for the browser and
deploys it.

## Ownership and boundaries

[ARCHITECTURE.md](ARCHITECTURE.md) maps dependencies and the main flows.

Keep game-specific offsets, save formats, and ROM assets in the game's
`-dataview` crate, and emulator hooks and registrations in its aggregator
crate. The app draws and edits every game's saves through the shared
models in `tango-gamesupport-common-dataview`. What one game alone has
(Battle Chip Challenge's program deck, BN4's mod cards, BN5 DS's party)
goes in that game's `-ui` crate, which implements
`tango-gamesupport-common-ui::GameUi`: it says what is shown and what a
choice does. If the shared lists don't suit it, its page's Slint goes in
that crate's `ui/` too, and is listed in `tango-ui/build.rs` and
`tango-ui/ui/games.slint`; what several games draw goes in
`tango-gamesupport-common-ui/ui`. Only the app depends on the `-ui` crates.

Every string is in `tango/locales`, in each language, and is looked up by
`tango-i18n`'s `t!` with a literal key; that crate's tests check that each
key used exists and that no language lacks one.

`tango-match` defines backend-independent simulation contracts.
`tango-session` exposes drivers advanced by the host; desktop threads
and the page's pump supply the pacing. Session code uses
`tango-platform` for waits that must also work in a browser. Transport lives in `tango-net`; the lobby
must not depend on library catalogs, sessions, or game backends. Offline
sessions must build with `--no-default-features` without transport code.
Hosts supply recording and stats sinks; session code must not write files.

The engine interfaces report tick and audio sample rates as
`num_rational::Ratio<u32>`. Keep those ratios exact through replay export;
use `num_traits::ToPrimitive` when pacing or resampling needs a float.

`tango-library` accesses storage and HTTP through its `Storage` and
`Http` traits. Their native adapters are behind `native`; in a browser
the app supplies an IndexedDB-backed memory image and fetch (`tango/src/web`). Shared code must
not bypass these adapters with direct filesystem or networking calls.

Within the larger modules:

- `tango/src/app/mod.rs` owns the app's state, what the screen shows, and
  where a key, a click or finished work goes; one module per screen
  (`edit`, `fight`, `patches`, `replays`, `running`, `settings`,
  `welcome`) keeps its handlers. `nav.rs` is the focus engine and
  `host.rs` what differs between a desktop and a browser.
- `tango/src/session.rs` starts sessions from library inputs and owns
  their sound, save persistence, and threads (or the page's pump), with
  their teardown.
- `tango-ui/ui` holds the Slint screens, and compiles the save views and
  editors from the `-ui` crates into them. They decide nothing: the app
  sets their globals and answers their callbacks. For a Slint editor's
  preview, pass the paths `tango-ui/build.rs` lists
  (`-L tango-ui=tango-ui/ui` and so on).
- `tango-session/src/pvp/` separates the public session controls from
  setup, frame driving, network supervision, and recording.
  `replay.rs` holds the playback session; `replay/workers.rs` its three
  loops and `replay/speed.rs` its speed dial.
- `tango-library::loadout` holds the `Selection` policy; its `Resolver`
  (`loadout/resolve.rs`) prepares and validates exact launch inputs for
  both hosts. `tango-gamesupport-common-dataview::model` owns
  save edits and snapshots; UI code formats its validation findings.
- `tango-lobby/src/state.rs` is the lobby state machine; the ready
  handshake (`handshake.rs`), the handoff into a match
  (`state/handoff.rs`), and the reconcile policy (`reconcile.rs`) extend
  it.
- `tango-library::rom::load` prepares a clean or patched ROM;
  `tango-library::replays::open` decodes a recording and applies its
  recorded versions, checking simulation compatibility, for playback,
  analysis, and export.
- `tango-match/src/screens.rs` is the multi-screen geometry the hosts
  and the video exporter present frames through; `seek.rs` holds the
  seek controller and the chase that serves it.
- `tango-library/src/patch/mod.rs` exposes the patch API and ROM patching.
  `catalog.rs` merges and scans metadata; `download.rs` fetches and
  validates packages. The public `patch::*` entry points remain stable.

## Dependencies and game features

Declare external dependencies used by multiple crates in the root
`[workspace.dependencies]` table, in alphabetical order. Members inherit
with `dependency.workspace = true`, adding their own features and
`optional = true` where needed. Preserve `default-features` settings:
Cargo adds workspace features to member features, and changing defaults
can accidentally pull native code into a browser build.

When adding a game, register its families in
`tango-library/src/game.rs` and add the corresponding `gamesupport-*`
feature to the library and the app. Include it in each `gamesupport-all`
list. The app's game features forward only to the library, and to the
game's `-ui` crate if it has one; that crate's `open` also goes in the list
in `tango/src/own.rs`.
`tools/check_workspace.py` checks
registration, feature forwarding, shared dependencies, workspace lints,
and architectural dependency boundaries.

Run `cargo fmt --all` after Rust edits. Keep comments about current
behavior and constraints beside the code; keep setup and architecture
explanations in the READMEs. ROM files are local inputs and are ignored
by Git.
