// Simple Hangman Program
// User gets five incorrect guesses
// Word chosen randomly from words.txt
// Inspiration from: https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html
// This assignment will introduce you to some fundamental syntax in Rust:
// - variable declaration
// - string manipulation
// - conditional statements
// - loops
// - vectors
// - files
// - user input
// We've tried to limit/hide Rust's quirks since we'll discuss those details
// more in depth in the coming lectures.
extern crate rand;
use rand::Rng;
use std::collections::HashSet;
use std::fs;
use std::hash::Hash;
use std::io;
use std::io::Write;

const NUM_INCORRECT_GUESSES: u32 = 5;
const WORDS_PATH: &str = "words.txt";

fn pick_a_random_word() -> String {
    let file_string = fs::read_to_string(WORDS_PATH).expect("Unable to read file.");
    let words: Vec<&str> = file_string.split('\n').collect();
    String::from(words[rand::thread_rng().gen_range(0, words.len())].trim())
}

// 按原单词字符顺序整理已猜中的字母（去重），并将猜错的字母附在后面
fn format_guessed_letters(secret_word: &str, guessed_history: &[char]) -> String {
    let mut result = String::new();
    let mut seen = HashSet::new();

    for c in secret_word.chars() {
        if guessed_history.contains(&c) && seen.insert(c) {
            result.push(c);
        }
    }

    for &c in guessed_history {
        if seen.insert(c) {
            result.push(c);
        }
    }

    result
}

fn main() {
    let secret_word = pick_a_random_word();
    // Note: given what you know about Rust so far, it's easier to pull characters out of a
    // vector than it is to pull them out of a string. You can get the ith character of
    // secret_word by doing secret_word_chars[i].
    let secret_word_chars: Vec<char> = secret_word.chars().collect();

    // Your code here! :)
    let mut cnt = NUM_INCORRECT_GUESSES;
    let mut guessed_history: Vec<char> = Vec::new();

    loop {
        let line: String = secret_word
            .chars()
            .map(|c| if guessed_history.contains(&c) { c } else { '-' })
            .collect();

        println!("The word so far is {}", line);
        println!(
            "You have guessed the following letters: {}",
            format_guessed_letters(&secret_word, &guessed_history)
        );
        println!("You have {} guesses left", cnt);
        print!("Please guess a letter: ");
        io::stdout().flush().expect("Error flushing stdout.");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Error reading line.");

        let ch = match guess.trim().chars().next() {
            Some(c) => c,
            None => continue,
        };

        if guessed_history.contains(&ch) {
            println!("You already guessed '{}', try another letter.", ch);
            continue;
        }
        guessed_history.push(ch);
        if secret_word.contains(ch) {
            if secret_word.chars().all(|c| guessed_history.contains(&c)) {
                println!(
                    "Congratulations you guessed the secret word: {}",
                    secret_word
                );
                break;
            }
        } else {
            cnt -= 1;
            println!("Sorry, that letter is not in the word");
            if cnt == 0 {
                println!("Sorry, you ran out of guesses!");
                break;
            }
        }
    }
}
