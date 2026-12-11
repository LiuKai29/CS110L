use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::process;

fn read_file_lines(filename: &String) -> Result<Vec<String>, io::Error> {
    let file = File::open(filename)?;
    let mut lines = Vec::new();

    for line in io::BufReader::new(file).lines() {
        let line_str = line?;
        lines.push(line_str);
    }
    Ok(lines)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Too few arguments.");
        process::exit(1);
    }
    let filename = &args[1];
    // Your code here :)
    let line = read_file_lines(filename).expect("Failed to read file");
    let word_count = line.iter().map(|line| line.split_whitespace().count()).sum::<usize>();
    println!("Word count: {}", word_count);
    println!("Line count: {}", line.len());
    let char_count = line.iter().map(|line| line.chars().count()).sum::<usize>();
    println!("Character count: {}", char_count);
}
