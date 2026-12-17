mod input;
mod task1;
mod task2;
mod task3;
mod task4;
mod task5;
mod task6;

use std::io;

const MAX: u8 = 12;
const YEAR: i32 = 2026;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input_string = String::new();

    io::stdin()
        .read_line(&mut input_string)
        .expect(&format!("Please enter a number between 1 and {}", MAX).to_string());

    let number: i32 = input_string.trim().parse().expect("expected a number");

    println!("Starting day {number}");

    let input = input::fetch_input(YEAR, number)?;

    match number {
        1 => task1::task1(input),
        // 2 => task2::task2(input),
        3 => task3::task3(input),
        4 => task4::task4(input),
        5 => task5::task5(input),
        6 => task6::task6(input),
        _ => println!("nice try"),
    }

    Ok(())
}
