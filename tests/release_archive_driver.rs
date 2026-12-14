#![cfg(any(target_os = "macos", windows))]
#[path = "support/release_package.rs"]
mod support;

use agentconductor::release_package::{binary_name, build_archive_from};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn checked(root: &Path, program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[tokio::test]
async fn committed_package_uses_exact_revision_and_records_verified_archive_hash() {
    let root = support::temp();
    let rust = checked(&root, "rustc", &["-vV"]);
    let host = rust
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .unwrap();
    support::fixture(&root, host);
    let binary = root.join("target/release").join(binary_name(host));
    fs::write(&binary, b"stale default binary").unwrap();
    let external = root.join("external-build");
    fs::create_dir(&external).unwrap();
    let binary = external.join(binary_name(host));
    fs::copy(env!("CARGO_BIN_EXE_agentconductor"), &binary).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"archive-fixture\"\nversion = \"{}\"\nedition = \"2024\"\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join(".gitignore"),
        "/target/\n/external-build/\n/dist/\n/.agentconductor/\n",
    )
    .unwrap();
    fs::remove_file(root.join("Cargo.lock")).unwrap();
    checked(&root, "cargo", &["generate-lockfile", "--offline"]);
    checked(&root, "git", &["init", "-b", "main"]);
    checked(&root, "git", &["add", "."]);
    checked(
        &root,
        "git",
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            "fixture",
        ],
    );
    let commit = checked(&root, "git", &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let original = fs::read(root.join("README.md")).unwrap();
    fs::write(root.join("README.md"), "unreviewed change").unwrap();
    assert!(
        build_archive_from(&root, &binary, &commit)
            .await
            .unwrap_err()
            .contains("commit tracked source changes")
    );
    assert!(!root.join("dist").exists());
    fs::write(root.join("README.md"), original).unwrap();

    assert!(
        build_archive_from(&root, &binary, "older-revision")
            .await
            .unwrap_err()
            .contains("rebuild")
    );
    assert!(!root.join("dist").exists());

    let report = build_archive_from(&root, &binary, &commit).await.unwrap();
    let archive = Path::new(report["archive"].as_str().unwrap());
    // The archive path is canonical (/private/var on macOS, \\?\ on Windows).
    assert!(archive.starts_with(root.join("dist").canonicalize().unwrap()));
    assert!(
        archive
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains(&commit[..12])
    );
    let checksum = format!("{:x}", Sha256::digest(fs::read(archive).unwrap()));
    assert_eq!(report["sha256"], checksum);
    assert_eq!(
        fs::read_to_string(root.join("dist/ARCHIVE-SHA256SUMS")).unwrap(),
        format!(
            "{checksum}  {}\n",
            archive.file_name().unwrap().to_string_lossy()
        )
    );
    checked(
        &root,
        "git",
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-m",
            "second fixture revision",
        ],
    );
    let next = checked(&root, "git", &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let second = build_archive_from(&root, &binary, &next).await.unwrap();

    for (commit, report) in [(&commit, &report), (&next, &second)] {
        let archive = Path::new(report["archive"].as_str().unwrap());
        let evidence = root
            .join(".agentconductor/verification/packaged-workflow")
            .join(archive.file_stem().unwrap());
        assert!(evidence.is_dir(), "missing revision evidence for {commit}");
        let smoke: Value =
            serde_json::from_slice(&fs::read(evidence.join("smoke.json")).unwrap()).unwrap();
        assert_eq!(smoke["manifest"]["source_commit"], *commit);
        assert_eq!(smoke["cases"].as_array().unwrap().len(), 4);
        assert!(
            evidence
                .join("commands")
                .read_dir()
                .unwrap()
                .next()
                .is_some()
        );
        assert!(archive.is_file());
    }
    fs::remove_dir_all(root).unwrap();
}
