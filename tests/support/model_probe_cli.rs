// Standalone subprocess fixture for the manual model-verification tests.
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::time::Duration;

fn main() {
    let model = std::env::args().nth(1).expect("model argument");
    let mut prompt = String::new();
    io::stdin().read_to_string(&mut prompt).unwrap();
    assert_eq!(prompt, "hi\n");
    let log = std::env::var_os("AC_PROBE_LOG").expect("fixture log");
    let mut file = OpenOptions::new().append(true).create(true).open(log).unwrap();
    writeln!(file, "{model}").unwrap();
    drop(file);

    let mode_file = std::env::var_os("AC_PROBE_MODE_FILE").expect("fixture mode");
    match (fs::read_to_string(mode_file).unwrap().trim(), model.as_str()) {
        ("reject", "second") => {
            println!(r#"{{"type":"failure","message":"fixture rejected second"}}"#);
        }
        ("slow", "first") => {
            std::thread::sleep(Duration::from_millis(2200));
            println!(r#"{{"type":"done"}}"#);
        }
        _ => println!(r#"{{"type":"done"}}"#),
    }
}
