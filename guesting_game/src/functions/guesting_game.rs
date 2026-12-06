//! Permainan tebak angka: membaca tebakan dan membandingkannya dengan angka rahasia.

use colored::Colorize;
use rand::RngExt;
use std::{cmp::Ordering, io};

pub fn guesting_game() {
    println!("Guesting the number!");

    let secret_number = rand::rng().random_range(1..101);
    println!("The secret number is: {}", secret_number);
    loop {
        println!("Please input your guess.");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a number!");
                continue;
            }
        };

        match compare_guess(guess, secret_number) {
            Ordering::Less => println!("{}", "Too small!".red()),
            Ordering::Greater => println!("{}", "Too large!".red()),
            Ordering::Equal => {
                println!("{}", "You win!".green());
                break;
            }
        }
        println!("You guessed {}", guess);
    }
}

fn compare_guess(guess: u32, secret_number: u32) -> Ordering {
    guess.cmp(&secret_number)
}

#[cfg(test)]
mod tests {
    use super::{Ordering, compare_guess};

    #[test]
    fn membandingkan_tebakan_dengan_angka_rahasia() {
        assert_eq!(compare_guess(3, 5), Ordering::Less);
        assert_eq!(compare_guess(5, 5), Ordering::Equal);
        assert_eq!(compare_guess(7, 5), Ordering::Greater);
        println!("Tebakan diklasifikasikan sebagai terlalu kecil, tepat, atau terlalu besar.");
    }
}
