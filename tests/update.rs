//! DD-135: release comparison, checksum verification and replacing the running executable.
use agentconductor::update;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ac-update-{name}-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn only_a_strictly_newer_release_counts() {
    let current = update::current();
    let mut parts: Vec<u64> = current
        .split('.')
        .take(3)
        .map(|p| p.parse().unwrap())
        .collect();
    assert!(!update::is_newer(&format!("v{current}")));
    parts[2] += 1;
    assert!(update::is_newer(&format!(
        "v{}.{}.{}",
        parts[0], parts[1], parts[2]
    )));
    assert!(!update::is_newer("v0.0.1"));
    assert!(!update::is_newer("nightly"));
}

#[test]
fn the_archive_must_match_its_published_checksum() {
    use sha2::{Digest, Sha256};
    let dir = scratch("verify");
    let archive = dir.join("agentconductor-x86_64-pc-windows-msvc-abc.zip");
    std::fs::write(&archive, b"package bytes").unwrap();
    let hash = format!("{:x}", Sha256::digest(b"package bytes"));
    let sums = format!(
        "{}  agentconductor-aarch64-apple-darwin-abc.zip\n{hash}  agentconductor-x86_64-pc-windows-msvc-abc.zip\n",
        "0".repeat(64)
    );
    let name = "agentconductor-x86_64-pc-windows-msvc-abc.zip";
    update::verify(&archive, name, &sums).unwrap();
    std::fs::write(&archive, b"tampered").unwrap();
    assert!(update::verify(&archive, name, &sums).is_err());
    assert!(update::verify(&archive, "missing.zip", &sums).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_running_executable_is_moved_aside_and_replaced() {
    let dir = scratch("replace");
    let binary = if cfg!(windows) {
        "agentconductor.exe"
    } else {
        "agentconductor"
    };
    let installed = dir.join("app").join(binary);
    std::fs::create_dir_all(installed.parent().unwrap()).unwrap();
    std::fs::write(&installed, b"old build").unwrap();
    let package = dir.join("unpacked/agentconductor-target-abc");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join(binary), b"new build").unwrap();

    update::replace(&installed, &package).unwrap();
    assert_eq!(std::fs::read(&installed).unwrap(), b"new build");
    assert_eq!(
        std::fs::read(update::leftover(&installed)).unwrap(),
        b"old build"
    );

    // A package without the executable leaves the installed one untouched.
    let empty = dir.join("unpacked/empty");
    std::fs::create_dir_all(&empty).unwrap();
    assert!(update::replace(&installed, &empty).is_err());
    assert_eq!(std::fs::read(&installed).unwrap(), b"new build");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn release_body_is_present_as_text_even_before_a_check() {
    assert!(update::status()["notes"].is_string());
}

#[cfg(target_os = "macos")]
#[test]
fn a_bundled_update_replaces_the_bundle_and_cleans_its_own_backup_on_startup() {
    use std::{fs, process::Command};

    let root = scratch("bundle-replace");
    let bundle = root.join("installed/AgentConductor.app");
    let executable = bundle.join("Contents/MacOS/agentconductor");
    fs::create_dir_all(executable.parent().unwrap()).unwrap();
    fs::write(&executable, "previous bundle").unwrap();
    let package = root.join("package");
    fs::create_dir(&package).unwrap();
    assert!(
        update::replace(&executable, &package)
            .unwrap_err()
            .contains("no AgentConductor.app")
    );
    assert_eq!(fs::read(&executable).unwrap(), b"previous bundle");
    let fresh = package.join("AgentConductor.app/Contents/MacOS/agentconductor");
    fs::create_dir_all(fresh.parent().unwrap()).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_agentconductor"), &fresh).unwrap();
    update::replace(&executable, &package).unwrap();

    let backup = update::leftover(&bundle);
    assert_eq!(
        fs::read(backup.join("Contents/MacOS/agentconductor")).unwrap(),
        b"previous bundle"
    );
    let unrelated = root.join("installed/Unrelated.app.old");
    fs::create_dir(&unrelated).unwrap();
    let mut previous = Command::new("/usr/bin/true").spawn().unwrap();
    let pid = previous.id();
    assert!(previous.wait().unwrap().success());
    let result = Command::new(&executable)
        .arg("--help")
        .env(update::WAIT_PID, pid.to_string())
        .env("HOME", root.join("home"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(executable.is_file());
    assert!(!backup.exists());
    assert!(unrelated.is_dir());
    fs::remove_dir_all(root).unwrap();
}
