use rand::prelude::*;
use std::io;
fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let secret = rand::rng().random_range(1..=100);

    println!("the secret number  is {secret}");

    let mut guess = String::new();
    // let mut guess: String = "hello".to_string();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
