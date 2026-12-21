//! Native crash capture, split across two processes: the
//! [`supervisor`] parent that writes logs and minidumps, and the
//! [`client`] hooks installed in the child UI process. The two meet
//! through the environment variables below.

pub mod client;
pub mod supervisor;

/// Set by the parent supervisor when it spawns the child UI
/// process. Presence of this env var (set to `"1"`) tells
/// `main` to skip the supervisor branch and just run the
/// app.
const CHILD_ENV_VAR: &str = "TANGO_CHILD";

/// Set by the supervisor to the `minidumper` IPC socket path the child
/// connects to for out-of-process crash dumps. Absent when the child is
/// launched directly (then native crashes just get a stderr note).
const CRASH_SOCKET_ENV_VAR: &str = "TANGO_CRASH_SOCKET";

/// Set to `software` for the window to be drawn without the GPU, as the
/// supervisor does when the app couldn't draw it with one (some Windows
/// machines have no OpenGL driver that works).
pub const RENDERER_ENV_VAR: &str = "TANGO_RENDERER";

/// The app's exit when its window couldn't be drawn at all with the GPU:
/// the supervisor starts it again with the software renderer.
pub const NO_RENDERER_EXIT: i32 = 75;

/// Whether this process draws its window without the GPU.
pub fn software_renderer() -> bool {
    std::env::var(RENDERER_ENV_VAR).as_deref() == Ok("software")
}

/// Whether this process is the supervised child UI rather than the
/// supervisor.
pub fn is_child() -> bool {
    std::env::var(CHILD_ENV_VAR).as_deref() == Ok("1")
}

/// Forget that a supervisor started this process, for one that inherited
/// the markers from a child rather than being handed them. Call only before
/// any other thread starts.
pub fn clear_child_env() {
    std::env::remove_var(CHILD_ENV_VAR);
    std::env::remove_var(CRASH_SOCKET_ENV_VAR);
}
