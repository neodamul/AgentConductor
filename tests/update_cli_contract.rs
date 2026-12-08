#![cfg(all(target_os = "macos", target_arch = "aarch64"))]
//! Installer integration against an owned executable and an offline release fixture.
use agentconductor::update;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const ARCHIVE: &str = "agentconductor-aarch64-apple-darwin-test.zip";
const NEXT: &str = "99.0.0";
const INSTALLED: &[u8] = b"#!/bin/sh\nprintf 'verified replacement\\n'\n";

struct Fixture {
    root: PathBuf,
    installed: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "ac-update-cli-{}",
            agentconductor::native_guard::session_id().unwrap()
        ));
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::create_dir(root.join("app-data")).unwrap();
        let installed = root.join("agentconductor");
        fs::copy(env!("CARGO_BIN_EXE_agentconductor"), &installed).unwrap();
        let curl = root.join("tools/curl");
        fs::write(
            &curl,
            r#"#!/bin/sh
while [ "$#" -gt 0 ]; do
  case "$1" in
    -o) destination="$2"; shift ;;
    https://*) url="$1" ;;
  esac
  shift
done
case "$url" in
  https://fixture.invalid/archive)
    /bin/cp "$AC_UPDATE_FIXTURE/package.zip" "$destination" ;;
  https://fixture.invalid/checksums)
    /bin/cat "$AC_UPDATE_FIXTURE/checksums" ;;
  https://api.github.com/*)
    /bin/cat "$AC_UPDATE_FIXTURE/release.json" ;;
  *) printf 'unexpected fixture URL\n' >&2; exit 97 ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(curl, fs::Permissions::from_mode(0o700)).unwrap();
        Self { root, installed }
    }

    fn launch(&self) -> Output {
        assert!(self.installed.starts_with(&self.root));
        self.command(&self.installed)
            .arg("update")
            .output()
            .unwrap()
    }

    fn command(&self, executable: &Path) -> Command {
        let mut command = Command::new(executable);
        command
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.root.join("tools").display()),
            )
            .env("HOME", self.root.join("app-data"))
            .env("AC_UPDATE_FIXTURE", &self.root);
        command
    }

    fn release(&self, body: &Value) {
        fs::write(
            self.root.join("release.json"),
            serde_json::to_vec(body).unwrap(),
        )
        .unwrap();
    }

    fn archive(&self, executable: bool) {
        let path = self.root.join("package.zip");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        let filename = if executable {
            "fixture/agentconductor"
        } else {
            "fixture/manual.txt"
        };
        zip.start_file(filename, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(INSTALLED).unwrap();
        zip.finish().unwrap();
        let sha = Sha256::digest(fs::read(path).unwrap());
        fs::write(self.root.join("checksums"), format!("{sha:x}  {ARCHIVE}\n")).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn release(tag: &str, assets: bool) -> Value {
    let assets = if assets {
        json!([
            {"name":"agentconductor-x86_64-pc-windows-msvc-fixture.zip","browser_download_url":"https://fixture.invalid/windows"},
            {"name":ARCHIVE,"browser_download_url":"https://fixture.invalid/archive"},
            {"name":"SHA256SUMS","browser_download_url":"https://fixture.invalid/checksums"}
        ])
    } else {
        json!([])
    };
    json!({"tag_name":tag,"assets":assets,"html_url":"https://fixture.invalid/release","body":"Fixture notes"})
}

fn assert_no_backup(path: &Path) {
    assert!(!update::leftover(path).exists());
    assert!(fs::read(path).unwrap().len() > INSTALLED.len());
}

#[test]
fn update_selects_published_version_and_swaps_only_its_verified_copy() {
    let fixture = Fixture::new();
    let mut draft = release("v100.0.0", false);
    draft["draft"] = true.into();
    fixture.release(&json!([
        draft,
        release("invalid", false),
        release(&format!("v{NEXT}"), true)
    ]));
    fixture.archive(true);
    let output = fixture.launch();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains(&format!("Updated to v{NEXT}")));
    assert_eq!(fs::read(&fixture.installed).unwrap(), INSTALLED);
    assert!(
        fs::metadata(update::leftover(&fixture.installed))
            .unwrap()
            .len()
            > INSTALLED.len() as u64
    );
    assert_eq!(
        fs::read_dir(fixture.root.join("app-data/.agentconductor/updates"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn update_refuses_untrusted_or_incomplete_release_and_preserves_the_installation() {
    let fixture = Fixture::new();
    fixture.release(&release(&format!("v{}", update::current()), false));
    let current = fixture.launch();
    assert!(current.status.success());
    assert!(String::from_utf8_lossy(&current.stdout).contains("latest release"));
    assert_no_backup(&fixture.installed);

    fixture.release(&json!([{"tag_name":"v100.0.0","draft":true}]));
    let draft = fixture.launch();
    assert!(!draft.status.success());
    assert!(String::from_utf8_lossy(&draft.stderr).contains("no release was found"));

    fixture.release(&release(&format!("v{NEXT}"), true));
    fixture.archive(true);
    fs::write(
        fixture.root.join("checksums"),
        format!("{}  {ARCHIVE}", "0".repeat(64)),
    )
    .unwrap();
    let tampered = fixture.launch();
    assert!(!tampered.status.success());
    assert!(String::from_utf8_lossy(&tampered.stderr).contains("published checksum"));
    assert_no_backup(&fixture.installed);

    fixture.archive(false);
    let missing = fixture.launch();
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("no AgentConductor executable"));
    assert_no_backup(&fixture.installed);
}

#[test]
fn desktop_update_recovers_from_checksum_failure_and_can_check_again() {
    if std::env::var_os("AC_UPDATE_STATUS_CHILD").is_some() {
        return check_desktop_update_in_isolated_process();
    }
    let fixture = Fixture::new();
    fixture.release(&json!([release(&format!("v{NEXT}"), true)]));
    fixture.archive(true);
    fs::write(
        fixture.root.join("checksums"),
        format!("{}  {ARCHIVE}\n", "0".repeat(64)),
    )
    .unwrap();
    let test_executable = std::env::current_exe().unwrap();
    let copied_test = fixture.root.join("test-runner");
    fs::copy(&test_executable, &copied_test).unwrap();
    let output = fixture
        .command(&copied_test)
        .args([
            "--exact",
            "desktop_update_recovers_from_checksum_failure_and_can_check_again",
            "--nocapture",
        ])
        .env("AC_UPDATE_STATUS_CHILD", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read(&copied_test).unwrap(),
        fs::read(test_executable).unwrap()
    );
    assert!(!update::leftover(&copied_test).exists());
}

fn check_desktop_update_in_isolated_process() {
    use agentconductor::ui::Room;
    use std::time::{Duration, Instant};

    let root = PathBuf::from(std::env::var_os("AC_UPDATE_FIXTURE").unwrap());
    let workspace = root.join("owned-room");
    let room = Room::startup(&workspace, &std::env::current_exe().unwrap()).unwrap();
    retained::verify_blocker(&room, &workspace);
    let call = |kind| room.dispatch(json!({"kind":kind}).to_string().as_bytes());
    let wait = || {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = call("update_status").unwrap();
            if status["phase"] == "idle" {
                return status;
            }
            assert!(Instant::now() < deadline, "update did not settle: {status}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    assert!(call("apply_update").is_err());
    call("check_update").unwrap();
    let status = wait();
    assert_eq!(status["latest"], NEXT);
    assert_eq!(status["notes"], "Fixture notes");
    assert_eq!(status["installable"], true);
    call("apply_update").unwrap();
    let status = wait();
    assert!(
        status["error"]
            .as_str()
            .is_some_and(|error| error.contains("checksum")),
        "{status}"
    );
    call("check_update").unwrap();
    let status = wait();
    assert!(status["error"].is_null(), "{status}");
    assert_eq!(status["installable"], true);
}

#[path = "update_cli_contract/retained.rs"]
mod retained;
