use std::{collections::HashMap, time::Instant};

pub fn task6(input: String) {
    let v1 = Instant::now();
    let v1_output = task6v1(input.clone(), false);
    let v1_duration = v1.elapsed();
    println!("v1 (part 1) -> {v1_output} ({:?})", v1_duration);

    // let v1 = Instant::now();
    // let v1_output = task6v1(input.clone(), true);
    // let v1_duration = v1.elapsed();
    // println!("v1 (part 2) -> {v1_output} ({:?})", v1_duration);
}

fn task6v1(input: String, part2: bool) -> i32 {
    let mut count = 0;

    let mut connections: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.split("\n") {
        if let Some((left, right)) = line.split_once('-') {
            let right_parts: Vec<i32> = right.split(',').filter_map(|s| s.parse().ok()).collect();
            let left_id = left.parse::<i32>().unwrap();

            if let Some(connection) = connections.get_mut(&left_id) {
                connection.extend_from_slice(&right_parts);
            } else {
                connections.insert(left_id, right_parts.clone());
            }

            for right_id in right_parts {
                if let Some(connection) = connections.get_mut(&right_id) {
                    connection.push(left_id);
                } else {
                    connections.insert(right_id, Vec::from([left_id]));
                }
            }
        }
    }

    let mut corners: Vec<i32> = Vec::new();
    let mut edges: Vec<i32> = Vec::new();
    let mut center: Vec<i32> = Vec::new();

    for (i, (id, links)) in connections.iter().enumerate() {
        match links.len() {
            2 => corners.push(*id),
            3 => edges.push(*id),
            _ => center.push(*id)
        }
    }

    return count;
}
