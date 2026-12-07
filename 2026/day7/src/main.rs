use std::{
    collections::{HashMap, VecDeque},
    time::Instant,
};

fn parse_input() -> HashMap<String, String> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_terminator("\n")
        .map(|line| {
            let (key, instruction) = line.split_once(' ').unwrap();
            (key.to_owned(), instruction.to_owned())
        })
        .collect()
}

fn dfs(start: String, input: &HashMap<String, String>) -> VecDeque<String> {
    let mut queue: VecDeque<String> = VecDeque::from([start]);
    let mut to_explore: VecDeque<String> = VecDeque::new();

    while let Some(node) = queue.pop_front() {
        if let Some(next_nodes) = next_instructions(&input[&node]) {
            next_nodes.iter().for_each(|new_node| {
                to_explore.push_front(new_node.clone());
                queue.push_back(new_node.clone());
            });
        }
    }

    to_explore
}

fn next_instructions(instruction: &str) -> Option<Vec<String>> {
    if let Some((_, letters)) = instruction.split_once("is between ") {
        return Some(
            letters
                .split(" and ")
                .into_iter()
                .map(|letter| letter.to_owned())
                .collect(),
        );
    }

    if let Some((_, letter)) = instruction.split_once("from ") {
        return Some(vec![letter.to_owned()]);
    }

    return None;
}

fn run_instruction(
    node: String,
    input: &HashMap<String, String>,
    coordinates_map: &mut HashMap<String, (i32, i32)>,
) {
    let instruction = &input[&node];

    if let Some((_, coordinates)) = instruction.split_once("is at ") {
        let (x, y) = coordinates.split_once(',').unwrap();

        let x: i32 = x.trim().parse().unwrap();
        let y: i32 = y.trim().parse().unwrap();

        coordinates_map.insert(node, (x, y));
        return;
    }

    if let Some((_, letters)) = instruction.split_once("is between ") {
        let (letter1, letter2) = letters.split_once(" and ").unwrap();

        let (x1, y1) = coordinates_map[letter1];
        let (x2, y2) = coordinates_map[letter2];

        let x = (x1 + x2) / 2;
        let y = (y1 + y2) / 2;

        coordinates_map.insert(node, (x, y));
        return;
    }

    if let Some((offsets, origin)) = instruction.split_once(" from ") {
        let offsets = offsets.split_once("is ").unwrap().1;

        let (dx, dy) = offsets.split_once(',').unwrap();

        let dx: i32 = dx.trim().parse().unwrap();
        let dy: i32 = dy.trim().parse().unwrap();

        let (x, y) = coordinates_map[origin];

        coordinates_map.insert(node, (x + dx, y + dy));
    }
}

fn part1(input: &HashMap<String, String>) -> (i32, i32) {
    let mut coordinates_map: HashMap<String, (i32, i32)> = HashMap::new();
    let mut q = dfs("SHOVEL".to_string(), &input);
    q.push_back("SHOVEL".to_string());

    while let Some(node) = q.pop_front() {
        run_instruction(node, input, &mut coordinates_map);
    }

    coordinates_map["SHOVEL"]
}

fn part2(input: &HashMap<String, String>) -> (i32, i32) {
    let mut coordinates_map: HashMap<String, (i32, i32)> = HashMap::new();
    let mut q = dfs("X".to_string(), &input);
    q.push_back("X".to_string());

    while let Some(node) = q.pop_front() {
        run_instruction(node, input, &mut coordinates_map);
    }

    coordinates_map["X"]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("Please provide an argument for which part to run");
        return;
    }

    let input = parse_input();
    let now = Instant::now();
    match args[1].as_str() {
        "1" => {
            println!("Part 1: {:?}", part1(&input));
        }
        "2" => {
            println!("Part 2: {:?}", part2(&input));
        }
        _ => println!("Invalid argument. Please use 1 or 2"),
    }
    println!("{:?}", now.elapsed());
}
