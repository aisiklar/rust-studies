use rand::prelude::*;
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("Guess the number!");

    let secret = rand::rng().random_range(1..=100);
    println!("the secret number  is {secret}");

    loop {
        println!("Please input your guess.");

        let int1: u32 = 234;
        let int2: u32 = 45;
        let div = int1 / int2;
        let fl1: f32 = 234.0;
        let fl2: f32 = 45.0;
        let divfl: f32 = fl1 / fl2;

        println!("div: {div}\n ");
        println!("divfl: {divfl}\n ");

        let mut guess = String::new();
        // let mut guess: String = "hello".to_string();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                print!("not a valid entry, please retry...\n");
                continue;
            }
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
