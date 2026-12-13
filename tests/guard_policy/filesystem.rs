use super::*;
#[test]
fn symlinks_hardlinks_and_special_files_are_refused_before_evaluation() {
    use std::os::unix::fs::symlink;
    let ws = Workspace::new();
    let external = Workspace::new();
    symlink(&external.0, ws.0.join("src/link")).unwrap();
    symlink(external.0.join("other.rs"), ws.0.join("src/alias.rs")).unwrap();
    fs::hard_link(external.0.join("other.rs"), ws.0.join("src/hard.rs")).unwrap();
    let fifo = std::ffi::CString::new(ws.0.join("src/fifo").to_str().unwrap()).unwrap();
    // SAFETY: `fifo` is a NUL-terminated CString that outlives the call; the result is asserted.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let policy = ws.policy();
    for path in [
        "src/link/other.rs",
        "src/link/new.rs",
        "src/alias.rs",
        "src/hard.rs",
        "src/fifo",
        "src",
    ] {
        for tool in ["Read", "Write"] {
            let input = if tool == "Read" {
                json!({"file_path":path})
            } else {
                json!({"file_path":path,"content":"bad"})
            };
            assert!(policy.classify(tool, &input).is_err(), "{tool}: {path}");
        }
    }
    assert!(Policy::new(&ws.0.join("src/link"), &["src".into()]).is_err());
    assert_eq!(
        fs::read_to_string(external.0.join("other.rs")).unwrap(),
        "fn other() {}\n"
    );
}

#[test]
fn replacing_the_workspace_at_the_same_path_invalidates_the_policy() {
    let ws = Workspace::new();
    let policy = ws.policy();
    let retained = ws.0.with_extension("retained");
    fs::rename(&ws.0, &retained).unwrap();
    fs::create_dir_all(ws.0.join("src")).unwrap();
    fs::write(ws.0.join("src/owned.rs"), "replacement").unwrap();
    let decision = policy.classify("Read", &json!({"file_path":"src/owned.rs"}));
    fs::remove_dir_all(retained).unwrap();
    assert!(
        decision.is_err(),
        "a matching path string does not prove workspace identity"
    );
}

#[test]
fn search_inputs_cannot_hide_unsupported_fields_or_escape_the_workspace() {
    let ws = Workspace::new();
    let policy = ws.policy();
    for (tool, input) in [
        ("Glob", json!({"pattern":"../../*"})),
        ("Grep", json!({"pattern":"secret","path":"../outside"})),
        (
            "Grep",
            json!({"pattern":"secret","permission_override":true}),
        ),
        ("Glob", json!({"pattern":"*","path":ws.0.parent().unwrap()})),
        ("Grep", json!({"pattern":"secret","multiline":"true"})),
    ] {
        assert!(policy.classify(tool, &input).is_err(), "{tool}: {input}");
    }
    // User decision 2026-10-13: searches confined to the workspace run at once; one aimed
    // at credentials or agent metadata still needs a decision.
    assert_eq!(
        policy
            .classify("Grep", &json!({"pattern":"todo","path":"src","-n":true}))
            .unwrap(),
        Disposition::Automatic
    );
    assert_eq!(
        policy
            .classify("Glob", &json!({"pattern":"src/**/*.rs","path":"."}))
            .unwrap(),
        Disposition::Automatic
    );
    // GitHub #1035: the workspace root itself, also with a trailing separator, is inside.
    let root = ws.0.to_str().unwrap();
    for path in [root.to_owned(), format!("{root}/")] {
        assert_eq!(
            policy
                .classify("Glob", &json!({"pattern":"**/*","path":path}))
                .unwrap(),
            Disposition::Automatic,
            "{path}"
        );
    }
    for (tool, input) in [
        ("Grep", json!({"pattern":"token","glob":".env*"})),
        ("Glob", json!({"pattern":"**/.git/config"})),
    ] {
        assert_eq!(
            policy.classify(tool, &input).unwrap(),
            Disposition::Human,
            "{input}"
        );
    }
}

#[test]
fn reading_a_missing_workspace_file_is_denied_without_aborting_the_worker() {
    let ws = Workspace::new();
    let policy = ws.policy();
    for path in ["src/missing.rs", "src/absent/nested.rs"] {
        assert!(matches!(
            policy
                .classify("Read", &json!({"file_path":ws.0.join(path)}))
                .unwrap(),
            Disposition::Deny(_)
        ));
    }
    assert!(matches!(
        policy
            .classify(
                "Edit",
                &json!({"file_path":"src/missing.rs","old_string":"a","new_string":"b"})
            )
            .unwrap(),
        Disposition::Deny(_)
    ));
    assert!(
        policy
            .classify("Read", &json!({"file_path":"/etc/hosts"}))
            .is_err()
    );
}
