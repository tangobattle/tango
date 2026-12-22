//! The program: all of it is the library's, which Android loads as it is.

#![cfg_attr(not(target_arch = "wasm32"), windows_subsystem = "windows")]

fn main() {
    tango::main();
}
