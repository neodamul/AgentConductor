use std::{path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let result = Command::new("git").args(args).output().ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim().to_owned())
}

pub(super) fn embed() {
    for input in [
        "build.rs",
        "build_support",
        "src",
        "docs",
        "schemas",
        "third_party",
        "Cargo.toml",
        "Cargo.lock",
        "hotfix.txt",
        "company-suffix.txt",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }
    let head = git(&["symbolic-ref", "-q", "HEAD"]);
    for name in ["HEAD", "index", "packed-refs"]
        .into_iter()
        .chain(head.as_deref())
    {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            let path = Path::new(&path);
            if path.exists() {
                println!("cargo:rerun-if-changed={}", path.display());
            } else if let Some(parent) = path.ancestors().skip(1).find(|parent| parent.is_dir()) {
                println!("cargo:rerun-if-changed={}", parent.display());
            }
        }
    }
    let commit = git(&["diff", "--quiet", "HEAD", "--"])
        .and_then(|_| git(&["rev-parse", "HEAD"]))
        .unwrap_or_else(|| "unverified-source".into());
    println!("cargo:rustc-env=AC_BUILD_COMMIT={commit}");
}
