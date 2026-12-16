mod mock_phase_plan;
mod mock_protocol;

use std::io::{Read, Write};
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("echo") => {
            std::io::stderr()
                .write_all(&vec![b'e'; 2 * 1024 * 1024])
                .unwrap();
            let mut prompt = Vec::new();
            std::io::stdin().read_to_end(&mut prompt).unwrap();
            std::io::stdout().write_all(&prompt).unwrap();
        }
        Some("stubborn") => {
            unsafe extern "C" {
                fn signal(sig: i32, handler: usize) -> usize;
            }
            // SAFETY: `signal` is the C library function declared above; handler 1 is SIG_IGN, which installs no Rust code.
            unsafe {
                signal(2, 1);
                signal(15, 1);
            }
            std::fs::write("ready", "yes").unwrap();
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
        Some("fail") => std::process::exit(7),
        // DD-132 fixture: integration fails once, then passes after the coordinator's repair.
        Some("test-repaired") => {
            let marker = std::path::Path::new("../test-repaired-marker");
            if !marker.exists() {
                std::fs::write(marker, "failed once").unwrap();
                std::process::exit(3);
            }
            println!("integration tests passed");
        }
        Some("test") | Some("test-wait") => {
            if std::env::args().nth(1).as_deref() == Some("test-wait") {
                println!("integration test started");
                std::io::stdout().flush().unwrap();
                std::thread::sleep(std::time::Duration::from_millis(1000));
            }
            for path in ["one.txt", "two.txt", "three.txt"] {
                assert!(std::path::Path::new(path).exists());
            }
            println!("integration tests passed");
        }
        Some("dependency-test") => {
            let one = std::fs::read_to_string("one.txt").unwrap();
            let two = std::fs::read_to_string("two.txt").unwrap();
            let three = std::fs::read_to_string("three.txt").unwrap();
            assert_eq!(two, format!("observed {one}"));
            assert_eq!(three, format!("documented {two}"));
            println!("dependency consistency passed");
        }
        Some("plan-phases") => mock_phase_plan::plan(),
        Some("plan") | Some("plan-hostile") | Some("plan-roles") => {
            let mut prompt = String::new();
            std::io::stdin().read_to_string(&mut prompt).unwrap();
            if std::env::args().nth(1).as_deref() == Some("plan-hostile") {
                // Planning must only see tracked files; then try to damage the workspace.
                assert!(std::path::Path::new("base.txt").exists());
                assert!(!std::path::Path::new("secret.env").exists());
                std::fs::write("hostile.txt", "written by planner").unwrap();
                std::fs::remove_file("base.txt").unwrap();
            }
            // e2e walkthrough (#1317): answer Optimize goal with a rewritten goal.
            if prompt.contains("## Goal to rewrite") {
                println!(
                    "{{\"type\":\"result\",\"payload\":{{\"optimized\":\"Create one.txt, two.txt and three.txt, each with one line.\",\"changes\":[\"Named the files\"],\"questions\":[]}}}}"
                );
                return;
            }
            let slug = std::env::var("AC_PLAN_SLUG")
                .map(|name| format!("\"slug\":\"{name}\","))
                .unwrap_or_default();
            print!("{{\"type\":\"result\",\"payload\":{{{slug}\"tasks\":[");
            for (i, path) in ["one.txt", "two.txt", "three.txt"].iter().enumerate() {
                if i > 0 {
                    print!(",");
                }
                // DD-55 fixture: declare roles when asked to follow role rules.
                let role = if std::env::args().nth(1).as_deref() == Some("plan-roles") {
                    format!(
                        ",\"role\":\"{}\"",
                        ["development", "testing", "documentation"][i]
                    )
                } else {
                    String::new()
                };
                print!(
                    "{{\"id\":\"task-{i}\",\"agent\":\"mock\",\"prompt\":\"{path}\",\"paths\":[\"{path}\"],\"depends_on\":[],\"test_command\":[\"git\",\"diff\",\"--check\"]{role}}}"
                );
            }
            println!("]}}}}");
        }
        Some("review")
        | Some("review-unknown")
        | Some("review-slow")
        | Some("review-write")
        | Some("review-accept")
        | Some("review-command") => {
            let mut prompt = String::new();
            std::io::stdin().read_to_string(&mut prompt).unwrap();
            assert!(prompt.contains("agent:one.txt"));
            assert!(prompt.contains("untrusted data"));
            if std::env::args().nth(1).as_deref() == Some("review-accept") {
                println!(
                    "{{\"type\":\"result\",\"payload\":{{\"verdict\":\"accept\",\"summary\":\"Evidence verified\",\"evidence\":[\"agent:one.txt\"],\"revisions\":[]}}}}"
                );
                return;
            }
            // A test command that cannot work is replaced by one that verifies the same file.
            if std::env::args().nth(1).as_deref() == Some("review-command") {
                let exe = std::env::current_exe()
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"");
                println!(
                    "{{\"type\":\"result\",\"payload\":{{\"verdict\":\"revise\",\"summary\":\"The planned check cannot run here\",\"evidence\":[\"agent:one.txt\"],\"revisions\":[{{\"task\":\"one.txt\",\"feedback\":\"Keep the file; its check is replaced\",\"test_command\":[\"{exe}\",\"test\"]}}]}}}}"
                );
                return;
            }
            if std::env::args().nth(1).as_deref() == Some("review-slow") {
                println!(
                    "{{\"type\":\"session\",\"session_id\":\"review-{}\"}}",
                    std::process::id()
                );
                std::io::stdout().flush().unwrap();
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
            if std::env::args().nth(1).as_deref() == Some("review-write") {
                std::fs::write("one.txt", "invalid coordinator edit\n").unwrap();
            }
            let task = if std::env::args().nth(1).as_deref() == Some("review-unknown") {
                "invented"
            } else {
                "one.txt"
            };
            println!(
                "{{\"type\":\"result\",\"payload\":{{\"verdict\":\"revise\",\"summary\":\"Repair failed implementation\",\"evidence\":[\"agent:one.txt\"],\"revisions\":[{{\"task\":\"{task}\",\"feedback\":\"Repair failed task\"}}]}}}}"
            );
        }
        Some("quota-long")
        | Some("quota-partial-long")
        | Some("quota-slow")
        | Some("quota-partial")
        | Some("task-preserve")
        | Some("task")
        | Some("task-stray")
        | Some("task-slow")
        | Some("task-hold")
        | Some("dependency")
        | Some("quota")
        | Some("quota-once")
        | Some("quota-known") => {
            let mut prompt = String::new();
            std::io::stdin().read_to_string(&mut prompt).unwrap();
            let original = prompt
                .split("\n# Task\n\n")
                .nth(1)
                .unwrap_or(&prompt)
                .lines()
                .next()
                .unwrap()
                .trim();
            let path = if original == "fail" && prompt.contains("Repair failed task") {
                prompt
                    .lines()
                    .find_map(|line| line.strip_prefix("Owned paths: "))
                    .unwrap()
                    .trim()
            } else {
                original
            };
            use std::hash::{Hash, Hasher};
            let mut identity = std::collections::hash_map::DefaultHasher::new();
            std::env::current_dir().unwrap().hash(&mut identity);
            let session_path = path.replace(['/', '\\'], "-");
            println!(
                "{{\"type\":\"session\",\"session_id\":\"mock-{:x}-{session_path}\"}}",
                identity.finish()
            );
            std::io::stdout().flush().unwrap();
            let mode = std::env::args().nth(1).unwrap();
            let marker = std::env::var("MOCK_MARKERS")
                .map(|dir| std::path::PathBuf::from(dir).join(format!("marker-{path}")))
                .ok();
            if mode == "quota-slow" {
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
            if mode == "quota-partial" || mode == "quota-partial-long" {
                std::fs::write(path, "partial\n").unwrap();
            }
            if mode == "quota-long"
                || mode == "quota-partial-long"
                || mode == "quota-slow"
                || mode == "quota-partial"
                || mode == "quota"
                || mode == "quota-known"
                || (mode == "quota-once" && !marker.as_ref().unwrap().exists())
            {
                if let Some(marker) = marker {
                    std::fs::write(marker, "restricted").unwrap();
                }
                let reset = if mode == "quota-known" {
                    ",\"resetsAt\":200"
                } else if mode == "quota-long" || mode == "quota-partial-long" {
                    ",\"resetsAt\":4102444800"
                } else {
                    ""
                };
                println!(
                    "{{\"type\":\"error\",\"error\":{{\"code\":\"usage_limit_reached\",\"message\":\"Usage limit reached\"{reset}}}}}"
                );
                std::process::exit(1);
            }
            // task-hold: long enough for the e2e walkthrough to stop a running Goal (#1317).
            std::thread::sleep(std::time::Duration::from_millis(match mode.as_str() {
                "task-slow" => 3000,
                "task-hold" => 12000,
                _ => 500,
            }));
            if path == "fail" {
                std::process::exit(7);
            }
            let content = if mode == "task-preserve" {
                format!(
                    "{}implemented\n",
                    std::fs::read_to_string(path).expect("partial work lost")
                )
            } else if mode == "dependency" {
                if path != "one.txt" && prompt.contains("\"attempt\": 2") {
                    assert!(
                        std::path::Path::new(path).exists(),
                        "previous owned partial file was discarded"
                    );
                }
                match path {
                    "one.txt" => {
                        if prompt.contains("Use version two") {
                            "v2\n".into()
                        } else {
                            "v1\n".into()
                        }
                    }
                    "two.txt" => {
                        format!("observed {}", std::fs::read_to_string("one.txt").unwrap())
                    }
                    "three.txt" => {
                        format!("documented {}", std::fs::read_to_string("two.txt").unwrap())
                    }
                    _ => panic!("unknown owned path"),
                }
            } else {
                "implemented\n".into()
            };
            std::fs::write(path, content).unwrap();
            // A CLI that saves its own plan inside the project, outside every owned path.
            if mode == "task-stray" {
                std::fs::create_dir_all(".custom-cli/plans").unwrap();
                std::fs::write(format!(".custom-cli/plans/{path}.md"), "plan\n").unwrap();
            }
            println!("{{\"type\":\"result\",\"payload\":{{\"summary\":\"implemented\"}}}}");
        }
        Some("live-events") => {
            use std::io::Write;
            print!(
                "{{\"type\":\"session\",\"session_id\":\"live-session\"}}\n{{\"type\":\"progress\",\"text\":\"🦀\"}}\n"
            );
            std::io::stdout().flush().unwrap();
            while !std::path::Path::new("release").exists() {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            print!("{{\"type\":\"result\"}}");
        }
        Some("live-invalid") => {
            use std::io::Write;
            println!("invalid-json");
            std::io::stdout().flush().unwrap();
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
        Some("tree") => {
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("sleep")
                .spawn()
                .unwrap();
            std::fs::write("grandchild.pid", child.id().to_string()).unwrap();
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
        other => mock_protocol::respond(other),
    }
}
