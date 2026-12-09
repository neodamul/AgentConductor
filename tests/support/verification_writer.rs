use std::io::Read;

fn main() -> std::io::Result<()> {
    // Read the request like a real agent CLI; exiting first breaks the worker's pipe.
    let mut request = String::new();
    std::io::stdin().read_to_string(&mut request)?;
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("owned fixture file");
    let text = args.next().expect("fixture content");
    std::fs::write(path, text)?;
    println!("{{\"type\":\"result\",\"payload\":{{\"summary\":\"fixture wrote its requested file\"}}}}");
    Ok(())
}
