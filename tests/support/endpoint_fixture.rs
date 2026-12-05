fn main() {
    // Drain the prompt so a broken stdin pipe cannot replace the CLI's exit evidence.
    std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink()).unwrap();
    let evidence = "Could not connect: connection refused";
    match std::env::args().nth(1).as_deref() {
        Some("verify") => {
            assert!(std::path::Path::new("one.txt").is_file());
            return;
        }
        Some("stderr") => eprintln!("{evidence}"),
        Some("stdout") => println!("{evidence}"),
        Some("retry") => {
            use std::io::Write;
            for _ in 0..3 {
                println!(r#"{{"type":"retrying","fault":{{"message":"connection refused"}}}}"#);
                std::io::stdout().flush().unwrap();
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
        _ => unreachable!(),
    }
    std::process::exit(17);
}
