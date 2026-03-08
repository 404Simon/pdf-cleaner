# pdf-cleaner

CLI Tool to strip out duplicate consecutive pages from a PDF. It strips all whitespace and checks if the text of page `n` is present in page `n+1`. If it matches, page `n` is flagged and deleted before the final document is saved.

1. Build: `cargo build --release`
2. Use: `./target/release/pdf-cleaner input.pdf output.pdf`
