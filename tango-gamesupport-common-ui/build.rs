fn main() {
    // A library, `@tango_gamesupport_common_ui`: see `tango-ui/build.rs`.
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(tayne_build::library_paths("../tango-ui/ui/tayne"))
        .as_library("tango_gamesupport_common_ui");
    slint_build::compile_with_config("ui/lib.slint", config).expect("the shared views compile");
}
