//! As much of the game as the recording requests touch.
use std::{marker::PhantomData, path::PathBuf};

#[path = "../../crates/horizon-client/src/game/modding/native_recording_files.rs"]
mod native_recording_files;
#[path = "../../crates/horizon-client/src/game/modding/native_recordings.rs"]
mod native_recordings;
#[cfg(test)]
#[path = "../../crates/horizon-client/src/game/modding/native_recordings_tests.rs"]
mod native_recordings_tests;

mod native_replay {
    use horizon_client::file_id::{reparse_point, valid_id};
    use mod_api::ReplayError;
    use std::path::{Path, PathBuf};
    include!(concat!(env!("OUT_DIR"), "/recording_path.rs"));
}

mod native_config_files {
    use std::sync::Mutex;
    pub(super) static REPLIES: Mutex<Vec<serde_json::Value>> = Mutex::new(Vec::new());

    pub(super) fn write_data(
        _: &str,
        path: &str,
        bytes: &[u8],
    ) -> Result<(), mod_api::ConfigFileError> {
        assert_eq!(path, "recordings-reply.json");
        let reply = serde_json::from_slice(bytes).expect("a reply is JSON");
        REPLIES.lock().unwrap().push(reply);
        Ok(())
    }
}

#[derive(Default)]
struct Replay {
    opening: Option<()>,
    queued: Option<()>,
    recording: String,
}

impl Replay {
    fn playing(&self) -> bool {
        !self.recording.is_empty()
    }
}

struct Game<'a> {
    replay: Replay,
    dir: PathBuf,
    _game: PhantomData<&'a ()>,
}

impl Game<'_> {
    fn recordings_dir(&self) -> PathBuf {
        self.dir.clone()
    }
    fn drop_stale_replay(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_client::studio::{McprWriter, Metadata};
    use std::time::{Duration, Instant};

    fn ask(game: &mut Game<'_>, request: &str) -> serde_json::Value {
        native_recording_files::written(
            "genmc_replay",
            "recordings-request.json",
            request.as_bytes(),
        );
        game.run_recording_requests();
        let start = Instant::now();
        loop {
            if let Some(reply) = native_config_files::REPLIES.lock().unwrap().pop() {
                return reply;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "no reply");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The requests as the mod writes them (`src/mail.rs` there), and what they do to the files.
    #[test]
    fn the_mods_requests_change_the_recordings() {
        let root = tempfile::tempdir().unwrap();
        let mut writer =
            McprWriter::new(root.path().join("trip.mcpr"), Metadata::default()).unwrap();
        for second in 0..5u8 {
            writer
                .write_packet(u32::from(second) * 1000, 1, &[second])
                .unwrap();
        }
        writer.finish(5000).unwrap();
        let mut game = Game {
            replay: Replay::default(),
            dir: root.path().to_owned(),
            _game: PhantomData,
        };

        // Another mod is not heard.
        native_recording_files::written(
            "other",
            "recordings-request.json",
            br#"{"id":9,"op":"delete","recordings":["trip"]}"#,
        );
        game.run_recording_requests();
        assert!(native_config_files::REPLIES.lock().unwrap().is_empty());

        let hello = ask(&mut game, r#"{"id":1,"op":"hello"}"#);
        assert_eq!((&hello["id"], &hello["ok"]), (&1.into(), &true.into()));
        let edit = ask(
            &mut game,
            r#"{"id":2,"op":"edit","recording":"trip","name":"part","cuts":[[0,1000]],"splits":[3000]}"#,
        );
        assert_eq!(edit["recordings"], serde_json::json!(["part_1", "part_2"]));

        game.replay.recording = "part_1".into();
        let remove = r#"{"id":3,"op":"delete","recordings":["trip","part_1"]}"#;
        assert_eq!(ask(&mut game, remove)["error"], "in_use");
        game.replay.recording.clear();
        assert_eq!(ask(&mut game, remove)["ok"], true);
        let rename = r#"{"id":4,"op":"rename","recording":"part_2","name":"Ada savaşı"}"#;
        assert_eq!(ask(&mut game, rename)["ok"], true);
        let left: Vec<String> = game.recordings().into_iter().map(|r| r.id).collect();
        assert_eq!(left, ["Ada savaşı"]);
    }
}
