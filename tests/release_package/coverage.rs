use super::*;

#[test]
fn sqlite_without_a_verified_source_disclaimer_cannot_be_packaged() {
    let root = temp();
    let target = "x86_64-pc-windows-msvc";
    let mut metadata = fixture(&root, target);
    metadata["packages"][0]["name"] = json!("libsqlite3-sys");
    let source = root.join("dependency/sqlite3");
    fs::create_dir_all(&source).unwrap();
    let sqlite = source.join("sqlite3.c");
    fs::write(&sqlite, "/* unrelated notice */\n").unwrap();
    let destination = root.join("dist/package");
    let error = assemble(&root, &destination, &metadata, target, &"d".repeat(40)).unwrap_err();
    assert!(error.contains("disclaimer not found"));
    assert!(!destination.exists());
    fs::write(&sqlite, "/* incomplete author disclaims copyright").unwrap();
    assert!(assemble(&root, &destination, &metadata, target, &"d".repeat(40)).is_err());
    assert!(!destination.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_metadata_and_dependency_identity_fail_before_publishing() {
    let target = "x86_64-pc-windows-msvc";
    for change in ["no-resolution", "no-packages", "path-name", "path-version"] {
        let root = temp();
        let mut metadata = fixture(&root, target);
        match change {
            "no-resolution" => metadata["resolve"]["nodes"] = json!(null),
            "no-packages" => metadata["packages"] = json!(null),
            "path-name" => metadata["packages"][0]["name"] = json!("../escape"),
            "path-version" => metadata["packages"][0]["version"] = json!("../escape"),
            _ => unreachable!(),
        }
        let destination = root.join("dist/package");
        assert!(
            assemble(&root, &destination, &metadata, target, &"a".repeat(40)).is_err(),
            "{change}"
        );
        assert!(!destination.exists());
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn readme_assets_must_resolve_inside_docs_and_exist() {
    let target = "x86_64-pc-windows-msvc";
    for link in ["docs/missing.png", "docs/../Cargo.lock", "docs/assets"] {
        let root = temp();
        let metadata = fixture(&root, target);
        fs::write(
            root.join("README.md"),
            format!("# Product\n![image]({link})\n"),
        )
        .unwrap();
        let destination = root.join("dist/package");
        assert!(
            assemble(&root, &destination, &metadata, target, &"a".repeat(40)).is_err(),
            "{link}"
        );
        assert!(!destination.exists());
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn readme_asset_symlink_cannot_escape_the_docs_directory() {
    use std::os::unix::fs::symlink;
    let root = temp();
    let target = "x86_64-pc-windows-msvc";
    let metadata = fixture(&root, target);
    symlink(root.join("Cargo.lock"), root.join("docs/assets/outside")).unwrap();
    fs::write(root.join("README.md"), "![x](docs/assets/outside)\n").unwrap();
    let destination = root.join("dist/package");
    assert!(assemble(&root, &destination, &metadata, target, &"a".repeat(40)).is_err());
    assert!(!destination.exists());
    fs::remove_dir_all(root).unwrap();
}
