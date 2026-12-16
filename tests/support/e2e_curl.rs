// GitHub #1312: the walkthrough's `curl`. Update checks read the release feed file named by
// AC_E2E_FEED instead of the network. GitHub #1317: messenger deliveries (`--config -` on stdin)
// to a host under `.e2e.invalid` are appended to AC_E2E_SENT. Every other request fails like an
// unreachable host.
use std::io::{Read, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.windows(2).any(|w| w[0] == "--config" && w[1] == "-") {
        let mut config = String::new();
        std::io::stdin().read_to_string(&mut config).unwrap();
        let url = config.lines().find_map(|l| l.strip_prefix("url = ")).unwrap_or_default();
        let sent = std::env::var_os("AC_E2E_SENT");
        if let (true, Some(path)) = (url.contains(".e2e.invalid/"), sent) {
            let body = config.lines().find_map(|l| l.strip_prefix("data-binary = ")).unwrap_or_default();
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(file, "{url} {body}").unwrap();
            print!("ok");
            return;
        }
        eprintln!("curl: (6) e2e: no network for {url}");
        std::process::exit(6);
    }
    let url = args.iter().find(|a| a.starts_with("https://")).cloned().unwrap_or_default();
    let feed = std::env::var("AC_E2E_FEED").ok();
    match feed.filter(|_| url.contains("/releases")) {
        Some(path) => print!("{}", std::fs::read_to_string(path).expect("feed file")),
        None => {
            eprintln!("curl: (6) e2e: no network for {url}");
            std::process::exit(6);
        }
    }
}
