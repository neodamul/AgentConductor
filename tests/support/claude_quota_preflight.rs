//! A signed-out Claude fixture that records which subprocess was launched.
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let marker = std::env::var_os("AC_QUOTA_LAUNCH_MARKER").unwrap();
    std::fs::write(marker, args.join(" ")).unwrap();
    assert_eq!(args, ["auth", "status", "--json"]);
    println!(r#"{{"loggedIn":false}}"#);
}
