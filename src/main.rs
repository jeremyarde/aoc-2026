use std::{
    collections::{HashMap, HashSet},
    ops::{Add, Mul},
};

fn main() {
    // day1();
    // day2();
    day3();
}

fn day3() {
    let input = include_str!("../../aoc-2026/input/day3.txt");

    let mut trees: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (y, line) in input.lines().enumerate() {
        let row_trees = trees.entry(y).or_default();
        for (x, c) in line.trim().chars().enumerate() {
            if c == '#' {
                row_trees.insert(x);
            }
        }
    }

    let mut squares = 0;
    // generate the pairs
    for (row, xs) in &trees {
        for tree_x in xs {
            for tree_x2 in xs {
                if tree_x >= tree_x2 {
                    continue;
                }
                let dist = tree_x2 - tree_x;
                // check down, down right from tree_x using dist
                if trees
                    .get(&(row + dist))
                    .is_some_and(|myset| myset.contains(tree_x) && myset.contains(tree_x2))
                {
                    squares += 1;
                }
            }
        }
    }

    println!("Part1 (axis-aligned): {}", squares);

    // part 2
    day3_2(input);
}

fn day3_2(input: &str) {
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.trim().chars().enumerate() {
            if c == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }

    let mut squares = 0;
    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            if (x1, y1) == (x2, y2) {
                continue;
            }

            // vector each point must follow
            let dx = x2 - x1;
            let dy = y2 - y1;

            if trees.contains(&(x1 - dy, y1 + dx)) && trees.contains(&(x2 - dy, y2 + dx)) {
                squares += 1;
            }
        }
    }

    println!("Part2 (all squares): {}", squares / 4);
}
fn day2() {
    let pattern: Vec<char> = "roygbv".chars().collect();
    let mut idx = 0;

    let program = include_str!("../../aoc-2026/input/day2.txt").trim();

    let mut steps = 0;

    for step in program.chars() {
        while pattern[idx] as char != step {
            steps += 1;
            idx = (idx + 1) % pattern.len();
        }

        steps += 1;
        idx = (idx + 1) % pattern.len();
    }
    // dont count steping after already complete
    steps -= 1;

    println!("Part1: {}", steps);

    // part 2
    day2_2();
}

fn day2_2() {
    let pattern = "roygbv";
    let program = include_str!("../../aoc-2026/input/day2.txt").trim();

    // Count remaining instructions for each color
    let mut counts = [0usize; 6];

    for c in program.chars() {
        let idx = pattern.find(c).unwrap();
        counts[idx] += 1;
    }

    let mut current = 0usize; // Start at red
    let mut total_distance = 0usize;

    while counts.iter().any(|&count| count > 0) {
        let mut best_idx = 0;
        let mut best_distance = 0;

        for (idx, &count) in counts.iter().enumerate() {
            if count == 0 {
                continue;
            }

            let distance = (idx + 6 - current) % 6;
            let distance = if distance == 0 { 6 } else { distance };

            if distance > best_distance {
                best_distance = distance;
                best_idx = idx;
            }
        }

        total_distance += best_distance;
        counts[best_idx] -= 1;
        current = best_idx;
    }

    println!("{total_distance}");
}

fn day1() {
    let input = include_str!("../../aoc-2026/input/day1.txt");

    let mut counts: HashMap<&str, i32> = HashMap::new();
    for line in input.lines() {
        if let Some(x) = counts.get_mut(line.trim()) {
            *x = *x + 1;
        } else {
            counts.insert(line.trim(), 1);
        }
    }

    // convert, sort
    let mut countlist: Vec<(&&str, &i32)> = counts.iter().collect();
    countlist.sort_by(|(_, b), (_, y)| y.cmp(b));
    let top3 = countlist
        .iter()
        .take(3)
        .into_iter()
        .fold(1, |acc, (x, _)| acc.mul(x.parse::<i32>().unwrap()));
    let bot3 = countlist
        .iter()
        .rev()
        .take(3)
        .into_iter()
        .fold(1, |acc, (x, _)| acc.mul(x.parse::<i32>().unwrap()));

    println!("{:#?}\nTop3: {}, Bot3: {}", countlist, top3, bot3);
}
