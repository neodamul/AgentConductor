use std::path::{Path, PathBuf};

fn source_files(root: &Path, result: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            source_files(&path, result);
        // src/ui/messages/*.json are locale data, exempt from the code line limit.
        } else if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("rs" | "py" | "js" | "cjs" | "mjs" | "css" | "html")
        ) {
            result.push(path);
        }
    }
}

#[test]
fn source_and_test_files_are_bounded_and_test_bodies_are_separate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for directory in ["src", "tests", "scripts", "examples", "build_support"] {
        let directory = root.join(directory);
        if directory.is_dir() {
            source_files(&directory, &mut files);
        }
    }
    if root.join("build.rs").is_file() {
        files.push(root.join("build.rs"));
    }
    files.sort();
    let mut violations = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let relative = path.strip_prefix(root).unwrap().display();
        let lines = text.lines().count();
        if lines > 300 {
            violations.push(format!("{relative}: {lines} lines (maximum 300)"));
        }
        if path.starts_with(root.join("src"))
            && (text.contains("#[test]") || text.contains("#[tokio::test"))
        {
            violations.push(format!("{relative}: test body belongs under tests/"));
        }
    }
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}
