fn main() {
    // A library: the crates above import it as `@tango_ui` (Cargo hands them
    // where it is, through this crate's `links`), and share its types and
    // globals rather than make their own.
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(tayne_build::library_paths("ui/tayne"))
        .as_library("tango_ui");
    slint_build::compile_with_config("ui/lib.slint", config).expect("the UI library compiles");
}
