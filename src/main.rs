use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

const MIN: u32 = 1;
const MAX: u32 = 100;

fn main() {
    println!("Guess the number between {MIN} and {MAX}!");

    let secret_number: u32 = rand::rng().random_range(MIN..=MAX);

    loop {
        println!("Please input your guess:");

        let mut guess = String::new();

        match io::stdin().read_line(&mut guess) {
            Ok(0) => {
                println!("No more input. The number was {secret_number}.");
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("Failed to read input: {e}");
                break;
            }
        }

        let Ok(guess) = guess.trim().parse::<u32>() else {
            println!("Please type a whole number.");
            continue;
        };

        if !(MIN..=MAX).contains(&guess) {
            println!("Your guess should be between {MIN} and {MAX}.");
            continue;
        }

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
