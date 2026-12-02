use std::{collections::HashMap, sync::LazyLock};

static WAYPOINTS: LazyLock<HashMap<char, i32>> =
    LazyLock::new(|| HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]));

fn parse_input() -> Vec<char> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .chars()
        .take_while(|c| *c != '\n')
        .collect()
}

fn part1(input: Vec<char>) -> i32 {
    let mut total = 0;
    let mut current = 'r';

    input.iter().for_each(|instruction| {
        total += calculate_distance(WAYPOINTS[&current], WAYPOINTS[&instruction]);
        current = *instruction;
    });

    total
}

fn part2(input: Vec<char>) -> i32 {
    let mut total = 0;
    let mut total_chars: HashMap<char, i32> = HashMap::new();

    input.iter().for_each(|c| {
        total += 6;
        total_chars
            .entry(*c)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    });

    total - calculate_adjustment(&total_chars)
}

fn calculate_distance(cur_val: i32, inst_val: i32) -> i32 {
    let distance = (inst_val - cur_val).rem_euclid(WAYPOINTS.len() as i32);

    if distance == 0 {
        return WAYPOINTS.len() as i32;
    }

    distance
}

// manual counting was easier then putting this together
fn calculate_adjustment(count: &HashMap<char, i32>) -> i32 {
    let mut remaining = count
        .keys()
        .filter(|c| **c != 'r')
        .copied()
        .collect::<Vec<char>>();

    let mut current = 'r';
    let mut adjustment = 0;

    while !remaining.is_empty() {
        let (index, distance) = remaining
            .iter()
            .enumerate()
            .map(|(i, &next)| (i, calculate_distance(WAYPOINTS[&current], WAYPOINTS[&next])))
            .max_by_key(|&(_, distance)| distance)
            .unwrap();

        current = remaining.remove(index);
        adjustment += (WAYPOINTS.len() as i32 - distance).abs();
    }

    adjustment
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("Please provide an argument for which part to run");
        return;
    }

    let input = parse_input();
    match args[1].as_str() {
        "1" => {
            println!("Part 1: {}", part1(input));
        }
        "2" => {
            println!("Part 2: {}", part2(input));
        }
        _ => println!("Invalid argument. Please use 1 or 2"),
    }
}
