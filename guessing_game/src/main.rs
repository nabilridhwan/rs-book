use rand::Rng;
use std::{cmp::Ordering, io};

struct GuessNumber {
    number: u32,
    hot_diff: u32,
    warm_diff: u32,
}

impl GuessNumber {
    fn new(hot_diff: u32, warm_diff: u32) -> GuessNumber {
        GuessNumber {
            number: rand::thread_rng().gen_range(1..=100),
            hot_diff,
            warm_diff,
        }
    }

    fn is_correct(&self, guess: &str) -> bool {
        self.number == guess.trim().parse::<u32>().unwrap_or(0)
    }

    fn hot_or_cold(&self, guess: &str) -> String {
        // Shadowing the guess variable to parse it into a number
        let guess = match guess.trim().parse::<u32>() {
            Ok(num) => num,
            Err(_) => {
                return String::from("Invalid input. Please enter a number between 1 and 100.");
            }
        };

        let difference = self.number.abs_diff(guess);

        match guess.cmp(&self.number) {
            Ordering::Equal => return String::from("On the dot!"),
            Ordering::Less => {
                if difference < self.hot_diff {
                    return String::from("Too low, but you're hot");
                } else if difference < self.warm_diff {
                    return String::from("Too low, but you're warm");
                } else {
                    return String::from("Too low, you're cold");
                }
            }
            Ordering::Greater => {
                if difference < self.hot_diff {
                    return String::from("Too high, but you're hot");
                } else if difference < self.warm_diff {
                    return String::from("Too high, but you're warm");
                } else {
                    return String::from("Too high, you're cold");
                }
            }
        }
    }

    fn get_number(&self) -> u32 {
        self.number
    }
}

fn main() {
    println!("Guess the number!");
    println!("Please input your guess (between 1 to 100):");

    let number: GuessNumber = GuessNumber::new(10, 20);
    let mut guess = String::new();
    let mut tries: u32 = 0;

    while !number.is_correct(&guess) {
        tries += 1;
        guess.clear();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        println!("You guessed: {guess}");
        println!("You are: {}", number.hot_or_cold(&guess));
    }

    println!(
        "The random number was: {}. You took {tries} tries to guess it. Well done!",
        number.get_number()
    );
}
