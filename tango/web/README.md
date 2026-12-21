# Tango in a browser

The same app as the desktop's, the `tango` crate built for
`wasm32-unknown-unknown`, in the page here: one canvas Slint draws into,
plus the page shell (icons, manifest, service worker, the COOP/COEP
headers). What differs from the desktop is in `tango/src/web` and
`tango/src/host.rs`: files are kept in the browser (IndexedDB) and come
in through **Settings → Add files…** (or the first-run screen), games run
on the page's own loop, and replays and videos go out as downloads. On a
phone or a tablet, a running game has a pad on the screen.
Direct `/host` and `/connect` links, Discord and updates are desktop-only.

## Build and serve

Install Rust nightly with `rust-src` and the `wasm32-unknown-unknown`
target, CMake, Ninja, `protoc`, wasi-sdk, and a wasm-aware libclang.
Install the `wasm-bindgen` CLI version matching `Cargo.lock`.
`wasm-opt` is optional; the deployment workflow uses Binaryen 131.
See [the web workflow](../../.github/workflows/web.yaml) for the complete
Linux toolchain setup.

From this directory:

```sh
rustup toolchain install nightly --component rust-src --target wasm32-unknown-unknown
export WASI_SDK_PATH=/path/to/wasi-sdk
export CC_wasm32_unknown_unknown="$WASI_SDK_PATH/bin/clang"
export AR_wasm32_unknown_unknown="$WASI_SDK_PATH/bin/llvm-ar"
# On macOS with Homebrew LLVM, for bindgen:
export LIBCLANG_PATH="$(brew --prefix llvm)/lib"
./build.sh
python3 serve.py 8080
```

Open `http://127.0.0.1:8080`. The DS backend requires shared WebAssembly
memory, so the server must send `Cross-Origin-Opener-Policy: same-origin`
and `Cross-Origin-Embedder-Policy: require-corp`. `serve.py` sends these
locally; `_headers` supplies them on Cloudflare Pages. A plain
`python3 -m http.server` does not send them and cannot run this build.

`build.sh` produces a self-contained `dist/` with the wasm module (in
parts of 20MiB, as Cloudflare Pages takes no file over 25), JS glue,
stylesheet, icons, and service worker. Override `FEATURES` to choose
games or `PROFILE` to choose a Cargo profile, for example:

```sh
FEATURES=gamesupport-bn6 PROFILE=dev ./build.sh
```

It is deployed to `web.tango.n1gp.net`. Files are kept the way Tango's
earlier web app (Tango Lite) kept them, but a browser gives each address
its own: what a player has on `lite.tango.n1gp.net` has to be brought in
again.
