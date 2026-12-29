extern crate embed_resource;

use tayne_build::licenses::{self, Font};

fn generate_rc(icon: &str) -> Result<String, Box<dyn std::error::Error>> {
    let major = std::env::var("CARGO_PKG_VERSION_MAJOR")?;
    let minor = std::env::var("CARGO_PKG_VERSION_MINOR")?;
    let patch = std::env::var("CARGO_PKG_VERSION_PATCH")?;
    Ok(format!(
        r#"#include "winver.h"

1 ICON "{icon}"

VS_VERSION_INFO VERSIONINFO
FILEVERSION    {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
BEGIN
BLOCK "StringFileInfo"
BEGIN
    BLOCK "040904b0"
    BEGIN
        VALUE "FileDescription", "Tango\0"
        VALUE "ProductVersion", "{major}.{minor}.{patch}.0\0"
        VALUE "FileVersion", "{major}.{minor}.{patch}.0\0"
        VALUE "OriginalFilename", "tango.exe\0"
        VALUE "Info", "https://tango.n1gp.net\0"
    END
END
BLOCK "VarFileInfo"
BEGIN
    VALUE "Translation", 0x0, 1200
END
END
"#
    ))
}

/// The fonts the UI bundles (`tango-ui/fonts`), each with its license.
const FONTS: &[Font] = &[
    Font {
        name: "Chakra Petch",
        license: "OFL-1.1",
        files: &["../tango-ui/fonts/chakra-petch/OFL.txt"],
    },
    Font {
        name: "Chakra Petch SC",
        license: "OFL-1.1",
        files: &["../tango-ui/fonts/chakra-petch-sc/OFL.txt"],
    },
    Font {
        name: "Corporate Logo",
        license: "OFL-1.1",
        files: &["../tango-ui/fonts/corporate-logo/OFL.txt"],
    },
    Font {
        name: "Noto Emoji",
        license: "OFL-1.1",
        files: &["../tango-ui/fonts/NotoEmoji-OFL.txt"],
    },
    Font {
        name: "Noto Sans",
        license: "Apache-2.0",
        files: &["../tango-ui/fonts/NotoSans-LICENSE.txt"],
    },
    Font {
        name: "Noto Sans CJK",
        license: "OFL-1.1",
        files: &["../tango-ui/fonts/NotoSansCJK-OFL.txt"],
    },
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS")?;

    // The three kinds of system the app is on, by name: a page is
    // `cfg(target_arch = "wasm32")`, a phone's app `cfg(phone)`, and the
    // rest `cfg(desktop)`.
    println!("cargo:rustc-check-cfg=cfg(phone, desktop)");
    if matches!(target_os.as_str(), "ios" | "android") {
        println!("cargo:rustc-cfg=phone");
    } else if std::env::var("CARGO_CFG_TARGET_ARCH")? != "wasm32" {
        println!("cargo:rustc-cfg=desktop");
    }

    licenses::write("tango", FONTS);

    if target_os == "windows" {
        // The icon (src/icon.png at 16, 32, 128 and 256 pixels, made with
        // ImageMagick) and the version. The .rc goes in OUT_DIR, so it names
        // the icon by its absolute path, with forward slashes (RC string
        // literals treat `\` as an escape; both rc.exe and windres accept
        // `/`).
        let icon = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR")?).join("icon.ico");
        println!("cargo:rerun-if-changed={}", icon.display());
        let icon = icon.to_string_lossy().replace('\\', "/");
        let rc_path = std::path::Path::new(&std::env::var("OUT_DIR")?).join("resource.rc");
        std::fs::write(&rc_path, generate_rc(&icon)?)?;
        embed_resource::compile(&rc_path);
    }

    Ok(())
}
