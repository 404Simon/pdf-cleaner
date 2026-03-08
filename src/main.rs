use lopdf::Document;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <input.pdf> <output.pdf>", args[0]);
        std::process::exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];

    println!("Loading PDF: {}...", input_path);

    let mut doc = match Document::load(input_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error loading PDF: {}", e);
            std::process::exit(1);
        }
    };

    let total_pages = doc.get_pages().len() as u32;
    let mut pages_to_delete = Vec::new();

    println!("Analyzing {} pages for duplicates...", total_pages);

    for i in 1..total_pages {
        let current_text = doc.extract_text(&[i]).unwrap_or_default();
        let next_text = doc.extract_text(&[i + 1]).unwrap_or_default();

        let curr_clean: String = current_text
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let next_clean: String = next_text.chars().filter(|c| !c.is_whitespace()).collect();

        if !curr_clean.is_empty() && next_clean.contains(&curr_clean) {
            pages_to_delete.push(i);
        }
    }

    println!(
        "Found {} consecutive slides. Deleting them now. This might take a while...",
        pages_to_delete.len()
    );

    if !pages_to_delete.is_empty() {
        doc.delete_pages(&pages_to_delete);
    }

    match doc.save(output_path) {
        Ok(_) => println!("Saved {}", output_path),
        Err(e) => eprintln!("Error saving PDF: {}", e),
    }
}
