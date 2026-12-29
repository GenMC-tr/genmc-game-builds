//! The game's replay files on their own, for their tests (see `Cargo.toml`).
#![allow(dead_code, unused_imports)]
// The game's modules name its library.
extern crate self as horizon_client;

#[path = "../../crates/horizon-client/src/file_id.rs"]
pub mod file_id;
#[path = "../../crates/horizon-client/src/packet_source.rs"]
pub mod packet_source;
#[path = "studio.rs"]
pub mod studio;

pub mod desktop {
    pub fn open_path(_: &std::path::Path) -> std::io::Result<()> {
        Ok(())
    }
}

#[path = "game.rs"]
mod game;
