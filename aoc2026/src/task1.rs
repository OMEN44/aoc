use std::{collections::HashMap, fs};

fn load() -> String {
    let contents = fs::read_to_string("src/task1_input.txt");

    match contents {
        Ok(contents) => contents,
        Err(_) => {
            println!("Error reading file");
            String::new()
        }
    }
}

pub fn task1() {
    println!("loading data...");

    let data_string = load();
    let data = data_string.split("\n").collect::<Vec<&str>>();

    let mut distribution: HashMap<i32, i32> = HashMap::new();

    for line in data {
        let number: i32 = line.parse().expect("expected a number");
        let count = distribution.entry(number).or_insert(0);
        *count += 1;
    }

    let mut keyval_pairs: Vec<(i32, i32)> = distribution.into_iter().collect();
    keyval_pairs.sort_by_key(|k| k.1);

    keyval_pairs.reverse();
    println!(
        "Output (part 1): {}",
        keyval_pairs[0].0 * keyval_pairs[1].0 * keyval_pairs[2].0
    );
    keyval_pairs.reverse();
    println!(
        "Output (part 2): {}",
        keyval_pairs[0].0 * keyval_pairs[1].0 * keyval_pairs[2].0
    );
}
