use std::{
    collections::HashMap,
    ops::{Add, Mul},
};

fn main() {
    day1();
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
