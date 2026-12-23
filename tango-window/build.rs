//! The window's Slint: `ui/app.slint`, built with the libraries it is drawn
//! with, and with the save views and editors of the games the app is built
//! with. Which games those are, Cargo says: each of this crate's
//! dependencies that is a Slint library tells its dependents its name and
//! crate (`DEP_<LINKS>_SLINT_LIBRARY_NAME`, `…_PACKAGE`), and a game's
//! library says it is one (`DEP_<LINKS>_GAME_UI`).

use std::path::{Path, PathBuf};

/// A game's library: its name, and the crate it is built in (which the
/// app's Rust knows the game's saves by, `GameUi::key`).
struct Game {
    name: String,
    package: String,
}

impl Game {
    /// What its parts are called here: `tango_gamesupport_bn6_ui`'s
    /// `TangoGamesupportBn6Ui…`.
    fn alias(&self) -> String {
        self.name
            .split('_')
            .map(|word| word[..1].to_uppercase() + &word[1..])
            .collect()
    }
}

fn main() {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("run by cargo"));
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("run by cargo"));
    let mut games: Vec<Game> = std::env::vars()
        .filter_map(|(key, name)| {
            let links = key.strip_prefix("DEP_")?.strip_suffix("_SLINT_LIBRARY_NAME")?;
            std::env::var(format!("DEP_{links}_GAME_UI")).ok()?;
            let package = std::env::var(format!("DEP_{links}_SLINT_LIBRARY_PACKAGE")).ok()?;
            Some(Game { name, package })
        })
        .collect();
    games.sort_by(|a, b| a.name.cmp(&b.name));

    // Each game's view, sheet and editor, shown on its own saves.
    let mut pages = String::from(
        "// Made by `tango-window/build.rs`: the games the app is built with, each\n\
         // showing its own saves with its library's `SaveView`, `SaveSheet` and `SaveEdit`.\n\n\
         import { BuildControls } from \"@tango_ui\";\n\
         import { BuildData, EditView, NoBuild } from \"@tango_gamesupport_common_ui\";\n",
    );
    for game in &games {
        let (name, alias) = (&game.name, game.alias());
        pages += &format!("import {{ SaveView as {alias}View, SaveSheet as {alias}Sheet, SaveEdit as {alias}Edit }} from \"@{name}\";\n");
    }
    pages += "\n// A save's build, read only.\nexport component GameView inherits Rectangle {\n    \
              in property <BuildData> data;\n    in property <BuildControls> nav;\n    \
              if root.data.game == \"\": NoBuild { width: 100%; height: 100%; data: root.data; nav: root.nav; }\n";
    for game in &games {
        pages += &format!(
            "    if root.data.game == \"{}\": {}View {{ width: 100%; height: 100%; data: root.data; nav: root.nav; }}\n",
            game.package,
            game.alias()
        );
    }
    pages += "}\n\n// A part of a save's build, on a sheet over a match.\nexport component GameSheet inherits VerticalLayout {\n    \
              in property <BuildData> data;\n";
    for game in &games {
        pages += &format!(
            "    if root.data.game == \"{}\": {}Sheet {{ data: root.data; }}\n",
            game.package,
            game.alias()
        );
    }
    pages += "}\n\n// Editing a save.\nexport component GameEdit inherits Rectangle {\n";
    for game in &games {
        pages += &format!(
            "    if EditView.game == \"{}\": {}Edit {{ width: 100%; height: 100%; }}\n",
            game.package,
            game.alias()
        );
    }
    pages += "}\n";
    write(&out.join("games.slint"), &pages);

    // The file the window is built from: every library imported here, for
    // Slint takes a type for a library's own (shared with that library's
    // crate, and so with the app) only from the imports of the file it
    // builds from; and then the window itself.
    let mut window = String::from(
        "// Made by `tango-window/build.rs`: the window, `ui/app.slint`, with every\n\
         // library it is drawn with imported here first.\n\n\
         import { Theme } from \"@tango_ui\";\n\
         import { EditView } from \"@tango_gamesupport_common_ui\";\n",
    );
    for game in &games {
        window += &format!(
            "import {{ SaveEdit as {}Edit }} from \"@{}\";\n",
            game.alias(),
            game.name
        );
    }
    window += "\nexport * from \"app.slint\";\n";
    let root = out.join("window.slint");
    write(&root, &window);

    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(tayne_build::library_paths("../tango-ui/ui/tayne"))
        .with_include_paths(vec![here.join("ui"), out]);
    slint_build::compile_with_config(root, config).expect("the window compiles");
}

/// (Only if it differs: a file written anew while this runs would read to
/// Cargo as changed since, and run it again on every build.)
fn write(path: &Path, text: &str) {
    if std::fs::read_to_string(path).ok().as_deref() != Some(text) {
        std::fs::write(path, text).expect("OUT_DIR is writable");
    }
}
