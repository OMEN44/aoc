use std::{collections::HashSet, time::Instant};

const _INPUT_TEST: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

pub fn task3(input: String) {
    let start1 = Instant::now();
    let v1 = task3v1(input.clone());
    let duration1 = start1.elapsed();
    println!("v1 took: {:?}, producing: {v1}", duration1);

    let start2 = Instant::now();
    let v2 = task3v2(input.clone());
    let duration2 = start2.elapsed();
    println!("v2 took: {:?}, producing: {v2}", duration2);

    let start3 = Instant::now();
    let v3 = task3v3(input.clone());
    let duration3 = start3.elapsed();
    println!("v3 took: {:?}, producing: {v3}", duration3);
}

fn task3v1(input: String) -> i32 {
    let raw_rows: Vec<&str> = input.split("\n").collect();

    // get a list of lists containing the unique pairs in a row
    let mut trees: Vec<Vec<(usize, usize)>> = Vec::new();

    for (_i, row) in raw_rows.iter().enumerate() {
        let mut row_trees: Vec<usize> = Vec::new();
        let mut current_row: Vec<(usize, usize)> = Vec::new();
        for (j, c) in row.chars().enumerate() {
            if c == '#' {
                row_trees.push(j)
            }
        }

        // generate pairs
        for k in 0..row_trees.len() {
            for l in (k + 1)..row_trees.len() {
                if l != k {
                    current_row.push((row_trees[k], row_trees[l]));
                }
            }
        }
        trees.push(current_row);
    }

    let mut count: i32 = 0;

    // for each pair in a row compare it to
    for (_i, top_row) in trees.iter().enumerate() {
        for pair in top_row {
            let next_row_index = _i + (pair.1 - pair.0);
            if !(next_row_index >= trees.len()) {
                if trees[next_row_index].contains(pair) {
                    count += 1;
                }
            }
        }
    }

    return count;
}

fn task3v2(input: String) -> i32 {
    let mut count = 0;

    let raw_rows: Vec<&str> = input.split("\n").collect();
    let max_width = raw_rows[0].len();
    let char_rows: Vec<Vec<char>> = raw_rows.into_iter().map(|l| l.chars().collect()).collect();

    // check each row
    for (y, row) in char_rows.clone().into_iter().enumerate() {
        for (x1, c1) in row.clone().into_iter().enumerate() {
            if c1 != '#' {
                continue;
            }
            // for each # find all remaining # in that row
            for (x2, c2) in row.clone().into_iter().skip(x1 + 1).enumerate() {
                if c2 != '#' {
                    continue;
                }
                // x2 has an offset from the skip function
                let pair = (x1, x2 + x1 + 1);

                // must be a square so only one should be checked for a matching # pair
                let i = y + (pair.1 - pair.0);
                if !(i >= max_width) {
                    let target_row = &char_rows[i];
                    if target_row[pair.0] == '#' && target_row[pair.1] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    return count;
}

const _INPUT2_TEST_5: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

const _INPUT2_TEST_196: &str = "#######
#######
#######
#######
#######
#######
#######
";

fn task3v3(input: String) -> i32 {
    let mut count = 0;

    let raw_rows: Vec<&str> = input.split("\n").collect();
    let height = raw_rows.len();
    let width = raw_rows[0].len();

    println!("{} {}", height, width);

    // Set of all the trees with lookup O(1)
    let mut trees_set: HashSet<(usize, usize)> = HashSet::new();
    // all the trees in order from top left to bottom right for iterating
    let mut trees: Vec<(usize, usize)> = Vec::new();

    for (y, row) in raw_rows.into_iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                trees_set.insert((x, y));
                trees.push((x, y));
            }
        }
    }

    /*
    find right angles until r is greater than the remaining space
    +-------+ +-------+ +-------+ +-------+
    |xxxxxxx| |xxxxxxx| |xxxxxxx| |xxxxxxx|
    |xxxxxxx| |xxxxxxx| |xxxxxxx| |xxxxx01|
    |xxxxxxx| |xxxxxxx| |xxxxxxx| |qlgb616|
    |xxx0137| |xxx0123| |xxxxxxx| |rmhc72b|
    |9521248| |a74145x| |xxxxxxx| |snid83g|
    |b64356a| |b852789| |xx01234| |toje94l|
    |ca879bc| |c9x3abc| |9515678| |upkfa5q|
    +-------+ +-------+ +-------+ +-------+
    Then if the right angle exists check for the 4th corner
    */

    for tree in trees
    // let tree = trees[0];
    {
        // -2 not -1 since a square cannot start along the right or bottom wall
        let right_space = width - tree.0 - 1;
        // println!("tree: ({}, {}), right: {right_space}, bottom: {down_space}", tree.0, tree.1);
        let total = std::cmp::max(
            (width - tree.0 - 1) * (height - tree.1), // horizontal lines
            (tree.0 + 1) * (height - tree.1 - 1),     // vertical lines
        );

        for i in 0..total {
            if right_space == 0 {
                continue;
            }
            let point_a = (tree.0 + i % right_space + 1, tree.1 + i / right_space);
            // println!("{i}: testing point: ({}, {})", point_a.0, point_a.1);
            if trees_set.contains(&point_a) {
                let b_offset_x = i / right_space;
                if b_offset_x >= (width - right_space) {
                    continue;
                }
                let point_b = (tree.0 - i / right_space, tree.1 + i % right_space + 1);
                // println!("\t{i}: testing point: ({}, {})", point_b.0, point_b.1);

                if trees_set.contains(&point_b) {
                    // println!("\t\tright angle!");
                    let final_point = (
                        point_b.0 + (point_a.0 - tree.0),
                        point_b.1 + (point_a.1 - tree.1),
                    );

                    if trees_set.contains(&final_point) {
                        // println!("FOUND ONE");
                        // println!();
                        count += 1;
                    }
                }
            }
        }
    }
    return count;
}
