# Tango

Tango provides rollback netplay for Mega Man Battle Network, with save
editors and replay playback and video export, as one app for desktops,
browsers, iPhones and Android. A keyboard or a gamepad can drive all of it.

## Build and run

Install Rust stable, a C/C++ compiler, CMake, Ninja, and Protocol Buffers
(`protoc`). Native dependencies include emulator and networking libraries
built from source. Platform package lists and release setup are in
[the native CI workflow](.github/workflows/ci.yaml).

```sh
cargo run --release --bin tango
```

The desktop app enables all supported games by default. For a build with
only one game, disable the defaults explicitly:

```sh
cargo run --release --bin tango --no-default-features --features gamesupport-bn6
```

Use `cargo build --release --bin tango` to build without launching.
Platform packaging scripts in `linux/`, `macos/`, and `win/` use the
optimized `release-dist` profile, and need Velopack's `vpk` on the `PATH`
at the version `tango/Cargo.toml` pins. On Linux, video export uses the
system's `ffmpeg`; every other system has encoders of its own.

`ios/build.sh` makes the IPA, unsigned, for AltStore and the like to install
(or, with `simulator`, an app for the Simulator). `android/build.sh` makes the
APK; it says what it needs at its top. The browser build is the same crate
with a separate toolchain and server requirements; see
[its build instructions](tango/web/README.md).

## Find your way around

| Area | Location | Responsibility |
| --- | --- | --- |
| App | `tango` | Application state, screens, input/audio/video; desktop updates; the browser host in `src/web` |
| UI | `tango-ui`; saves' views in `tango-gamesupport-*-ui` | The Slint screens, widgets, theme and fonts the app drives |
| Library | `tango-library` | Game registry, catalogs, shared loadout preparation and stats persistence |
| Sessions | `tango-session` | Single-player, optional netplay, training, replay drivers |
| Match engine | `tango-match` | Backend interfaces, rollback coordination, audio, telemetry |
| Emulators | `tango-backend-mgba`, `tango-backend-melonds` | GBA and DS implementations |
| Matchmaking | `tango-lobby`, `tango-net-protocol` | Lobby state and wire messages |
| Transport / platform | `tango-net`, `tango-platform` | Connections, reconnect, portable tasks and timers |
| Replays | `tango-replay`, `tango-replay-renderer` | Recording format and video export |
| Game interface | `tango-gamesupport` | ROM identity, save/editor contracts, engine hooks |
| Per-game support | `tango-gamesupport-<game>` | Registration and game-specific engine integration |
| Save and ROM data | `tango-gamesupport-<game>-dataview` | Binary layouts, parsing, assets |
| Shared game support | `tango-gamesupport-common*` | Telemetry, parsing, save models |

Per-game crates join the workspace through path dependencies. A plain
root build uses `default-members`. Use explicit packages when checking
portable code.

[ARCHITECTURE.md](ARCHITECTURE.md) traces session startup, netplay, and
replay processing. [CONTRIBUTING.md](CONTRIBUTING.md) documents checks and
how to add a game or dependency.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md).
Tango links GPL-licensed [melonDS](https://melonds.kuribo64.net/).
The game-support crates in this repository use the same license.
