use std::collections::HashMap;
use std::io::Result;
use std::{env, fs, process};

fn word_count(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1
    }
    counts
}

fn main() -> Result<()> {
    let Some(filename) = env::args().nth(1) else {
        eprintln!("Usage: word_count <filename>");
        process::exit(1);
    };
    let contents = fs::read_to_string(filename)?;
    let counts = word_count(&contents);
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    for (word, count) in pairs.iter().take(10) {
        println!("{}: {}", word, count)
    }
    Ok(())
}
