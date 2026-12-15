// GitHub #1312: the walkthrough's `curl`. Update checks read the release feed file named by
// AC_E2E_FEED instead of the network; every other request fails like an unreachable host.
fn main() {
    let url = std::env::args().skip(1).find(|a| a.starts_with("https://")).unwrap_or_default();
    let feed = std::env::var("AC_E2E_FEED").ok();
    match feed.filter(|_| url.contains("/releases")) {
        Some(path) => print!("{}", std::fs::read_to_string(path).expect("feed file")),
        None => {
            eprintln!("curl: (6) e2e: no network for {url}");
            std::process::exit(6);
        }
    }
}
