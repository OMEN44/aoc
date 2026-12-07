mod task1;

use std::io;
use task1::task1;

const MAX: u8 = 1;

fn main() {
    let mut input_string = String::new();

    io::stdin()
        .read_line(&mut input_string)
        .expect(&format!("Please enter a number between 1 and {}", MAX).to_string());

    let number: i32 = input_string.trim().parse().expect("expected a number");

    println!("Starting day {number}");
    
    match number {
        1 => task1(),
        _ => println!("nice try")
    }

}
