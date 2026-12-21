use std::path::Path;

/// The crates whose markup the UI is drawn with besides its own: `ui/` in
/// each, imported as `@crate-name/file.slint`.
const GAME_UIS: [&str; 3] = [
    "tango-gamesupport-common-ui",
    "tango-gamesupport-bcc-ui",
    "tango-gamesupport-bn5ds-ui",
];

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = here.parent().expect("the crate is in the workspace");
    let mut libraries = std::collections::HashMap::from([("tango-ui".to_string(), here.join("ui"))]);
    libraries.extend(GAME_UIS.map(|name| (name.to_string(), workspace.join(name).join("ui"))));
    let config = slint_build::CompilerConfiguration::new().with_library_paths(libraries);
    slint_build::compile_with_config("ui/app.slint", config).expect("the UI compiles");
}
