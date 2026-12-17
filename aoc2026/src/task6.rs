use std::{
    collections::{HashMap, HashSet},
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
    let v1_output = task6v1(test_1.clone(), false);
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

    for line in input.split("\n").filter(|l| *l != "") {
        if let Some((left, right)) = line.split_once('-') {
            let right_parts: Vec<i32> = right.split(',').filter_map(|s| s.parse().ok()).collect();
            let left_id = left.parse::<i32>().unwrap();

            print!("{left_id} -> {:?}, adding: ", right_parts);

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
            println!("{:?}", new);
        } else {
            println!("fail: {:?}", line);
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

    // Create a 2d map
    let mut map: Vec<Vec<i32>> = Vec::new();
    // assuming its a square
    let side_len = connections.len().isqrt();
    let mut row: Vec<i32> = Vec::new();
    row.resize(side_len, -1);
    map.resize(side_len, row);
    map[0][0] = first_corner_id;

    println!("cons: {:?}", connections);

    let mut visited: HashSet<i32> = HashSet::new();
    visited.insert(first_corner_id);

    // create the first row
    // let first_row = map[0].clone();
    for x in 0..map[0].len() - 1 {
        print!("testing: {} -> ", map[0][x]);
        let links = connections.get(&map[0][x]).unwrap();
        print!("{:?}", links);
        for link in links {
            if !visited.contains(link) && (edges.contains(link) || corners.contains(link)) {
                println!(", inserting: {} @ ({}, {0})", *link, x + 1);
                map[0][x + 1] = *link;
                visited.insert(*link);
                break;
            }
        }
        println!("{:?}", map);
    }

    // for (y, row) in map.iter().enumerate() {
    //     for (x, value) in row.iter().enumerate() {
    //         let links = connections.get(value).unwrap();
    //         for link in links {
    //             if edges.contains(link) {

    //             }
    //         }
    //     }
    // }

    // for id in map[0] {
    //     for link in connections.get(&id).unwrap() {
    //         if edges.contains(link) {}
    //     }
    // }

    // let mut visited: HashSet<i32> = HashSet::from([first_corner_id]);
    // let mut map: Vec<Vec<i32>> = Vec::new();
    // // assuming its a square
    // let side_len = connections.len().isqrt();
    // map.push(Vec::from([first_corner_id]));
    // map[0].resize(side_len, -1);

    // let mut q: Vec<i32> = Vec::from([first_corner_id]);
    // if let Some(first_corner) = connections.get(corners.) {
    //     while !connected_corner {

    //     }
    // }

    return count;
}

fn _task6v2() -> i32 {
    let _count = 0;

    // find by comparing euclidian distances. just not sure how to calcuate distance for all 4 without a flood search

    return _count;
}
