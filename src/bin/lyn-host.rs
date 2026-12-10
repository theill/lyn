//! Keeps Lyn's shells running while its window comes and goes. Lyn starts this on
//! demand; see `lyn::host`.

fn main() {
    if let Err(error) = lyn::host::serve() {
        eprintln!("lyn-host: {error}");
        std::process::exit(1);
    }
}
