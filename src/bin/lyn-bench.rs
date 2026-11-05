use alacritty_terminal::{Term, event::VoidListener, vte::ansi};
use lyn::session::{Metadata, ShellObserver, Size};
use std::time::Instant;
fn main() {
    println!(
        "Lyn terminal-core benchmark · {} · {}",
        std::env::consts::ARCH,
        env!("CARGO_PKG_VERSION")
    );
    println!("5 runs; median; parser + bounded command capture; 120 × 40; 20,000 history lines\n");
    let cases = [
        (
            "plain",
            "Compiling lyn v0.1.0 — finished successfully in 0.12s\r\n",
        ),
        (
            "ANSI",
            "\x1b[38;2;148;188;232m src/main.rs\x1b[0m \x1b[32m✓\x1b[0m build completed \x1b[2K\r\n",
        ),
        (
            "Unicode",
            "Æblegrød · blåbær · København · 日本語 · e\u{301} · λ → ∑\r\n",
        ),
    ];
    for (name, line) in cases {
        let data = line.repeat(200_000);
        for (label, chunk_size) in [("byte dispatch", 1), ("8 KiB batches", 8192)] {
            let mut samples = Vec::new();
            for _ in 0..5 {
                let mut term = Term::new(
                    alacritty_terminal::term::Config {
                        scrolling_history: 20_000,
                        ..Default::default()
                    },
                    &Size {
                        columns: 120,
                        rows: 40,
                    },
                    VoidListener,
                );
                let mut parser: ansi::Processor = ansi::Processor::new();
                let mut observer = ShellObserver::default();
                let mut metadata = Metadata::default();
                observer.advance(b"\x1b]777;command;benchmark\x07", &mut metadata);
                let start = Instant::now();
                for chunk in data.as_bytes().chunks(chunk_size) {
                    parser.advance(&mut term, chunk);
                    observer.advance(chunk, &mut metadata);
                }
                samples.push(start.elapsed().as_secs_f64());
                std::hint::black_box(&term);
            }
            samples.sort_by(f64::total_cmp);
            let seconds = samples[2];
            println!(
                "{name:8} {label:15} {:8.1} MiB/s   {:8.2} ms   {:.1} MiB",
                data.len() as f64 / 1048576.0 / seconds,
                seconds * 1000.0,
                data.len() as f64 / 1048576.0
            );
        }
    }
}
