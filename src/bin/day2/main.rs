use std::collections::HashMap;

const INPUT: &str = include_str!("input.txt");

fn part1(input: &str) -> i32 {
    let waypoints = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut current_index = waypoints.get(&'r').unwrap();
    let mut full_distance = 0;
    for c in input.chars() {
        let target_index = waypoints.get(&c).unwrap();
        let mut distance = target_index - current_index;
        if distance < 1 {
            distance += 6
        }
        current_index = target_index;
        full_distance += distance;
    }
    return full_distance;
}
fn part2(input: &str) -> i32 {
    let waypoints = HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by(|a, b| waypoints.get(&b).unwrap().cmp(&waypoints.get(&a).unwrap()));

    let mut current_index = waypoints.get(&'r').unwrap();
    let mut full_distance = 0;
    for c in chars {
        let target_index = waypoints.get(&c).unwrap();
        let mut distance = target_index - current_index;
        if distance < 1 {
            distance += 6
        }
        current_index = target_index;
        full_distance += distance;
    }
    return full_distance;
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
