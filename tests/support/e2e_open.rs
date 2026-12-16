// GitHub #1317: stands in for open/explorer/xdg-open in the e2e harness build; appends its arguments
// as one line to the file named by AC_E2E_OPENED so a walkthrough step can check what was opened.
use std::io::Write;

fn main() {
    let line = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if let Some(path) = std::env::var_os("AC_E2E_OPENED") {
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(file, "{line}").unwrap();
    }
}
