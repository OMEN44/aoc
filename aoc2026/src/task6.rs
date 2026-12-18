use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};

pub fn task6(input: String) {
    let test: String = String::from(
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    ); // from aoc
    let test_1: String = String::from(
        "19-7,15
8-15
10-17,19
24-18,19
9-23,5
23-25
14-1,20
2-21,16
11-2,23,18
17-25,24,11
6-25,10,1,20
3-9
4-13
21-4
15-12
12-20,10
22-7,24,13
18-13,21
5-25,1
16-3,23
7-8",
    );
    /*
    8-- 7--22--13-- 4
    |   |   |   |   |
    15--19--24--18--21
    |   |   |   |   |
    12--10--17--11--2
    |   |   |   |   |
    20-- 6--25--23--16
    |   |   |   |   |
    14--1-- 5-- 9-- 3
     */

    let v1 = Instant::now();
    let v1_output = task6v1(test.clone(), false);
    let v1_duration = v1.elapsed();
    println!("v1 (part 1) -> {v1_output} ({:?})", v1_duration);

    let v1 = Instant::now();
    let v1_output = task6v1(test.clone(), true);
    let v1_duration = v1.elapsed();
    println!("v1 (part 2) -> {v1_output} ({:?})", v1_duration);
}

fn task6v1(input: String, part2: bool) -> i32 {
    let mut count = 0;

    let mut connections: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.split("\n").filter(|l| *l != "") {
        if let Some((left, right)) = line.split_once('-') {
            let right_parts: Vec<i32> = right.split(',').filter_map(|s| s.parse().ok()).collect();
            let left_id = left.parse::<i32>().unwrap();

            let mut new: Vec<i32> = Vec::new();
            if let Some(connection) = connections.get_mut(&left_id) {
                connection.extend_from_slice(&right_parts);
            } else {
                connections.insert(left_id, right_parts.clone());
                new.push(left_id);
            }

            for right_id in right_parts {
                if let Some(connection) = connections.get_mut(&right_id) {
                    connection.push(left_id);
                } else {
                    connections.insert(right_id, Vec::from([left_id]));
                    new.push(right_id);
                }
            }
        } else {
        }
    }

    let mut first_corner_id = -1;
    let mut corners: HashSet<i32> = HashSet::new();
    let mut edges: HashSet<i32> = HashSet::new();
    let mut center: HashSet<i32> = HashSet::new();

    for (id, links) in &connections {
        match links.len() {
            2 => {
                corners.insert(*id);
                if first_corner_id == -1 {
                    first_corner_id = *id;
                }
            }
            3 => {
                edges.insert(*id);
            }
            _ => {
                center.insert(*id);
            }
        };
    }

    let targets: HashSet<i32> = HashSet::from([1, 2, 3, 7]);
    let mut target_positions: HashMap<i32, (usize, usize)> = HashMap::new();

    if targets.contains(&first_corner_id) {
        target_positions.insert(first_corner_id, (0, 0));
    }

    // Create a 2d map
    let mut map: Vec<Vec<i32>> = Vec::new();
    // assuming its a square
    let side_len = connections.len().isqrt();
    let mut row: Vec<i32> = Vec::new();
    row.resize(side_len, -1);
    map.resize(side_len, row);
    map[0][0] = first_corner_id;

    let mut visited: HashSet<i32> = HashSet::new();
    visited.insert(first_corner_id);

    // create the first row
    for x in 0..map[0].len() - 1 {
        let links = connections.get(&map[0][x]).unwrap();
        for link in links {
            if !visited.contains(link) && (edges.contains(link) || corners.contains(link)) {
                map[0][x + 1] = *link;
                visited.insert(*link);
                break;
            }
        }
    }

    for y in 0..side_len - 1 {
        for x in 0..side_len {
            let last = map[y][x];
            let children = connections[&last].clone();
            for id in children {
                if !visited.contains(&id) {
                    map[y + 1][x] = id;
                    visited.insert(id);
                }
                if targets.contains(&id) && !target_positions.contains_key(&id) {
                    target_positions.insert(id, (x, y + 1));
                }
            }
        }
    }

    for (j, row) in map.iter().enumerate() {
        for (i, item) in row.iter().enumerate() {
            print!("{:^4}", item);
            if i != row.len() - 1 {
                print!("--");
            }
        }
        println!();
        if j != map.len() - 1 {
            for _ in 0..row.len() {
                print!(" |    ");
            }
        }
        println!();
    }

    if !part2 {
        count = map[side_len / 2][side_len / 2];
    } else {
        let mut positive_x = 1;
        let mut positive_y = 1;

        println!("{:?}", target_positions);
        println!("{{7: (12, 22), 1: (11, 20), 2: (10, 22), 3: (12, 20)}}");

        println!(
            "position checkes:\n - 1 -> {}\n - 2 -> {}\n - 3 -> {}\nmeaning 7 -> {}, {}",
            // target_positions[&1] == (47, 30),
            // target_positions[&2] == (29, 59),
            // target_positions[&3] == (56, 35),
            target_positions[&1] == (11, 20),
            target_positions[&2] == (10, 22),
            target_positions[&3] == (12, 20),
            12,
            22
        )
    }

    return count;
}

fn _task6v2() -> i32 {
    let _count = 0;

    // find by comparing euclidian distances. just not sure how to calcuate distance for all 4 without a flood search

    return _count;
}
