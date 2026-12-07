fn main() {
    if let Err(e) = goofy_assets::run(std::env::args().skip(1).collect()) {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}
