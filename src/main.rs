use std::{
    collections::HashMap,
    ops::{Add, Mul},
};

fn main() {
    // day1();
    day2();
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
