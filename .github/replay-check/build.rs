//! `recording_path` as the game has it: its file needs the whole game, the function doesn't.
use std::{env, fs, path::Path};

fn main() {
    let from = "../crates/horizon-client/src/game/modding/native_replay.rs";
    println!("cargo:rerun-if-changed={from}");
    let source = fs::read_to_string(from).expect("the game's native_replay.rs");
    let start = source
        .find("pub(super) fn recording_path(")
        .expect("recording_path is in native_replay.rs");
    let end = start + source[start..].find("\n}\n").expect("the function ends") + 3;
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("recording_path.rs");
    fs::write(out, &source[start..end]).unwrap();
}
