fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("owned fixture file");
    let text = args.next().expect("fixture content");
    std::fs::write(path, text)?;
    println!("{{\"type\":\"result\",\"payload\":{{\"summary\":\"fixture wrote its requested file\"}}}}");
    Ok(())
}
