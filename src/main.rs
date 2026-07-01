use std::collections::HashMap;
use std::io::Result;
use std::{env, fs, process};

fn word_count(text: &str) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1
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
    let k = pairs.len().min(10);
    if k > 0 {
        let cmp = |a: &(&str, u32), b: &(&str, u32)| b.1.cmp(&a.1).then(a.0.cmp(&b.0));
        pairs.select_nth_unstable_by(k - 1, cmp);
        pairs[..k].sort_unstable_by(cmp);
    }
    for (word, count) in &pairs[..k] {
        println!("{}: {}", word, count)
    }
    Ok(())
}
