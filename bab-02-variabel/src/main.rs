use std::{cmp::Ordering, io};

use rand::RngExt;

fn main() {
    println!("Guess the number");

    let secret_number = rand::rng().random_range(1..=100); //untuk membuat nilai acak di terminal 1-100

    println!("The secret number is: {secret_number}");

    loop { // untuk me loop seluruh function nya sampai kita benar
        println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => continue,
    };

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => {
            println!("You win!");
            break;
        } // untuk menampilkan parameter angka
      }
    }
}
