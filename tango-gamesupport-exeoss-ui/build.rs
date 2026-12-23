fn main() {
    // (What tells the window a game's library from the others it imports.)
    println!("cargo::metadata=GAME_UI=yes");
    // A library, `@tango_gamesupport_exeoss_ui`: see `tango-ui/build.rs`.
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(tayne_build::library_paths("../tango-ui/ui/tayne"))
        .rust_module("markup")
        .as_library("tango_gamesupport_exeoss_ui");
    slint_build::compile_with_config("ui/lib.slint", config).expect("the game's markup compiles");
}
