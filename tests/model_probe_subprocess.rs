// GitHub #1352: use the native metadata request and a real CLI subprocess on every platform.
use agentconductor::ui::setup::Startup;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

struct Fixture {
    root: PathBuf,
    startup: Startup,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "ac model probe {}",
            agentconductor::native_guard::session_id().unwrap()
        ));
        fs::create_dir(&root).unwrap();
        let executable = match std::env::var_os("AC_TEST_MODEL_PROBE_CLI") {
            Some(path) => PathBuf::from(path),
            None => {
                let executable = root.join(format!("probe{}", std::env::consts::EXE_SUFFIX));
                let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
                let source =
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/model_probe_cli.rs");
                assert!(
                    Command::new(rustc)
                        .arg(source)
                        .arg("-o")
                        .arg(&executable)
                        .status()
                        .unwrap()
                        .success()
                );
                executable
            }
        };
        // A prebuilt app and fixture let a local VM execute these same tests without building in the guest.
        let app = std::env::var_os("AC_TEST_MODEL_PROBE_APP")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_agentconductor")));
        let startup = Startup::open(&root.join("workspace"), &app).unwrap();
        let fixture = Self { root, startup };
        fixture.mutate(json!({"kind":"save_profiles","profiles":[{
            "id":"local","parser":"custom","executable":executable,"args":["{model}"],
            "event_types":{"done":"result","failure":"error"},
            "environment":{
                "AC_PROBE_LOG":fixture.root.join("invocations"),
                "AC_PROBE_MODE_FILE":fixture.root.join("mode")
            }
        }]}));
        fixture
    }

    fn snapshot(&self) -> Value {
        self.startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap()
    }

    fn mutate(&self, mut packet: Value) {
        packet["revision"] = self.snapshot()["revision"].clone();
        self.startup
            .dispatch(packet.to_string().as_bytes())
            .unwrap();
    }

    fn set_mode(&self, mode: &str) {
        fs::write(self.root.join("mode"), mode).unwrap();
    }

    fn save_catalog(&self, models: &[&str], seconds: u16) {
        self.mutate(
            json!({"kind":"catalog","agent":"local","probe_timeout_seconds":seconds,
            "catalog":{"models":models,"source":"test","queried_at":1,"cli_version":"1"}}),
        );
    }

    fn discover(&self, recheck: bool) -> Value {
        self.mutate(json!({"kind":"discover","agent":"local","recheck":recheck}));
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let status = self.snapshot();
            let job = &status["metadata_job"];
            if job["state"] != "running" {
                assert_eq!(job["state"], "completed", "{job}");
                return status["config"]["profiles"][0]["catalog"]["checks"].clone();
            }
            assert!(Instant::now() < deadline, "unfinished model probe: {job}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn assert_invocations(&self, expected: &[&str]) {
        let lines = fs::read_to_string(self.root.join("invocations")).unwrap();
        assert_eq!(lines.lines().collect::<Vec<_>>(), expected);
    }

    fn finish(self) {
        drop(self.startup);
        // The Windows worker can briefly retain file handles after reporting completion.
        for _ in 0..20 {
            match fs::remove_dir_all(&self.root) {
                Ok(()) => return,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
                Err(_) => std::thread::sleep(Duration::from_millis(50)),
            }
        }
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn both_explicit_verifications_probe_each_id_and_refresh_the_result() {
    let fixture = Fixture::new();
    fixture.set_mode("accept");
    fixture.save_catalog(&["first", "second"], 15);
    let initial = fixture.discover(true);
    assert_eq!(initial["first"]["verified"], true);
    assert_eq!(initial["second"]["verified"], true);
    fixture.assert_invocations(&["first", "second"]);

    fixture.set_mode("reject");
    assert_eq!(fixture.discover(false), initial);
    fixture.assert_invocations(&["first", "second"]);
    let updated = fixture.discover(true);
    assert_eq!(updated["first"]["verified"], true);
    assert_eq!(updated["second"]["verified"], false);
    assert_eq!(updated["second"]["reason"], "fixture rejected second");
    fixture.assert_invocations(&["first", "second", "first", "second"]);
    fixture.finish();
}

#[test]
fn the_same_cli_times_out_at_one_second_and_succeeds_with_a_higher_limit() {
    let fixture = Fixture::new();
    fixture.set_mode("slow");
    fixture.save_catalog(&["first"], 1);
    let timed_out = fixture.discover(true);
    assert_eq!(timed_out["first"]["verified"], false);
    assert_eq!(
        timed_out["first"]["reason"],
        "the probe timed out after 1 s"
    );

    fixture.save_catalog(&["first"], 15);
    assert_eq!(fixture.discover(true)["first"]["verified"], true);
    fixture.assert_invocations(&["first", "first"]);
    fixture.finish();
}
