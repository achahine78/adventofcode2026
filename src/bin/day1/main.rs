use std::collections::HashMap;

const INPUT: &str = include_str!("input.txt");

fn part1(input: &str) -> u64 {
    let mut map: HashMap<&str, u64> = HashMap::new();
    for line in input.lines() {
        *map.entry(line).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&str, u64)> = map.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    let a: u64 = pairs[0].0.parse().unwrap();
    let b: u64 = pairs[1].0.parse().unwrap();
    let c: u64 = pairs[2].0.parse().unwrap();

    a * b * c
}

fn part2(input: &str) -> u64 {
    let mut map: HashMap<&str, u64> = HashMap::new();
    for line in input.lines() {
        *map.entry(line).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&str, u64)> = map.into_iter().collect();
    pairs.sort_by(|a, b| a.1.cmp(&b.1));

    let a: u64 = pairs[0].0.parse().unwrap();
    let b: u64 = pairs[1].0.parse().unwrap();
    let c: u64 = pairs[2].0.parse().unwrap();

    a * b * c
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
