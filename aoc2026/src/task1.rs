use std::fs;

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

    let data = load().split("\n");
    for line in data {
        println!("{line}");
    }
}