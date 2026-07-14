use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Welcome to the Lottery Game!");
    println!("Enter your lucky number between 1 and 10:");

    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read input");

    let guess: u32 = guess.trim().parse().expect("Please type a number!");
    let secret_number = rand::thread_rng().gen_range(1..=10);

    println!("The winning number is: {secret_number}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small! Try again."),
        Ordering::Greater => println!("Too big! Try again."),
        Ordering::Equal => println!("Congratulations! You won the lottery!"),
    }
}
