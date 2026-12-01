use std::collections::HashMap;

fn parse_input() -> Vec<i32> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_whitespace()
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

fn part1(input: Vec<i32>) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();

    input.iter().for_each(|id| {
        map.entry(*id).and_modify(|count| *count += 1).or_insert(1);
    });

    let mut sorted: Vec<(&i32, &i32)> = map.iter().collect();
    sorted.sort_by(|(_, a), (_, b)| b.cmp(a));

    sorted[0].0 * sorted[1].0 * sorted[2].0
}

fn part2(input: Vec<i32>) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();

    input.iter().for_each(|id| {
        map.entry(*id).and_modify(|count| *count += 1).or_insert(1);
    });

    let mut sorted: Vec<(&i32, &i32)> = map.iter().collect();
    sorted.sort_by(|(_, a), (_, b)| a.cmp(b));

    sorted[0].0 * sorted[1].0 * sorted[2].0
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
