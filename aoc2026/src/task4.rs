use std::{collections::HashMap, time::Instant};

pub fn task4(input: String) {
    let v1 = Instant::now();
    let v1_output = task4v1(input.clone(), false);
    let v1_duration = v1.elapsed();
    println!("v1 (part 1) -> {v1_output} ({:?})", v1_duration);

    let v1 = Instant::now();
    let v1_output = task4v1(input.clone(), true);
    let v1_duration = v1.elapsed();
    println!("v1 (part 2) -> {v1_output} ({:?})", v1_duration);
}

const PLACEHOLDER: &u8 = &('?' as u8);

fn task4v1(input: String, part2: bool) -> i32 {
    let mut count = 0;

    let lines: Vec<String>;
    if !part2 {
        lines = input.split("\n").map(|s| s.trim().to_string()).collect();
    } else {
        let one_line = input.replace("\n", "");
        lines = one_line.split("\n").map(|s| s.trim().to_string()).collect();
    };

    for line in lines {
        let mut characters: Vec<u8> = Vec::new();
        let mut first_index: HashMap<u8, usize> = HashMap::new();

        let bytes = line.as_bytes();
        if bytes.len() == 0 {
            continue;
        }
        let mut first_char_index: i32 = -1;
        let mut last_char_index = bytes.len() - 1;

        // println!("{line}");

        for (i, c) in bytes.iter().enumerate() {
            // print!("{c} ({})", *c as char);
            if c != PLACEHOLDER {
                if !first_index.contains_key(c) {
                    first_index.insert(*c, i);
                }

                // we want to skip preceeding ?
                if first_char_index == -1 {
                    first_char_index = i as i32;
                }
            }
            if bytes[last_char_index] == *PLACEHOLDER && last_char_index != 0 {
                last_char_index -= 1;
            }
            // print!(
            //     " first found: {}, last index: {}",
            //     first_char_index, last_char_index
            // );
            if first_char_index != -1 {
                characters.push(*c);

                // print!(", pushing ({}, {})", *c, i);
            }
            // println!()
        }

        // 1 digit needed
        if first_char_index == -1 || first_index.len() <= 1 {
            count += 1;
            // println!("1 char line: \t{line}");
            // println!();
            // println!();
            continue;
        }

        if last_char_index != 0 && last_char_index > first_char_index as usize {
            let range = 0..(last_char_index - first_char_index as usize + 1);
            // println!("{:?}", range);
            if let Some(sub) = characters.get(range) {
                characters = sub.to_vec();
            }
        }
        // println!(
        //     ">>>> {:?}",
        //     std::str::from_utf8(&characters.clone().iter().map(|c| c.0).collect::<Vec<u8>>())
        //         .expect("Invalid UTF-8")
        // );

        // println!("testing pattern:");
        for i in 2..=characters.len()
        // maybe -1
        {
            let mut pattern = characters[0..i].to_vec();
            let mut found_pattern = true;
            for (ci, c) in characters.iter().enumerate() {
                let index = ci % i;
                // print!(
                //     "{ci} % {i} -> {index}: (is c: {}, is ?: {})\t",
                //     pattern[index].0 == *c,
                //     *c != *PLACEHOLDER
                // );
                if *c == *PLACEHOLDER {
                    continue;
                }
                // print!(
                // "\tcan char {} fit into pattern ({:?}) at {index}, ",
                // *c as char,
                // std::str::from_utf8(&pattern).expect("Invalid UTF-8") // std::str::from_utf8(&pattern.clone().iter().map(|c| c.0).collect::<Vec<u8>>())
                //   .expect("Invalid UTF-8")
                // );
                // println!(
                // "condition: {} == {} ({}) || {} == {} ({}) -> ({})",
                // pattern[index] as char,
                // *c as char,
                // pattern[index] == *c,
                // pattern[index] as char,
                // *PLACEHOLDER as char,
                // pattern[index] == *PLACEHOLDER,
                // pattern[index] == *c || pattern[index] == *PLACEHOLDER
                // );
                if pattern[index] == *c || pattern[index] == *PLACEHOLDER {
                    pattern[index] = *c;
                } else {
                    found_pattern = false;
                    break;
                }
                // print!(
                //     "{:?} -> ",
                //     std::str::from_utf8(&pattern.clone().iter().map(|c| c.0).collect::<Vec<u8>>())
                //         .expect("Invalid UTF-8")
                // );
            }
            // println!();
            if found_pattern {
                // println!("found! adding {i}");
                count += i as i32;
                break;
            }
        }

        // println!();
        // println!();
        // println!();

        // remove trailing ?
    }

    return count;
}
