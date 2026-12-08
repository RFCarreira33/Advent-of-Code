use std::{collections::VecDeque, time::Instant};

#[derive(Debug)]
struct Input {
    seed: String,
    start: usize,
    lenght: usize,
    needed: usize,
}

fn parse_input() -> Input {
    let mut seed: String = String::new();
    let mut start: usize = 0;
    let mut lenght: usize = 0;

    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_terminator("\n")
        .for_each(|line| {
            let (mut key, mut value) = line.split_once(": ").unwrap();
            key = key.trim();
            value = value.trim();

            match key {
                "Seed" => seed = value.to_string(),
                "Password start" => start = value.trim().parse::<usize>().unwrap(),
                "Password length" => lenght = value.trim().parse::<usize>().unwrap(),
                _ => panic!("NOOOOOOOOOO"),
            }
        });

    Input {
        seed,
        start,
        lenght,
        needed: start + lenght,
    }
}

fn part1(input: &Input) -> String {
    let mut result: Vec<char> = Vec::new();

    (input.start - 1..input.needed - 1)
        .into_iter()
        .for_each(|x| {
            result.push(find_inverse_index(x, input));
        });

    result.iter().collect()
}

fn part2(input: &Input) -> String {
    let new_start = input.start - 1 + 100000000000000;
    let new_end = new_start + input.lenght;
    let mut result: Vec<char> = Vec::new();

    (new_start..new_end).into_iter().for_each(|x| {
        result.push(find_inverse_index(x, input));
    });

    result.iter().collect()
}

fn find_inverse_index(index: usize, input: &Input) -> char {
    if index < input.seed.len() {
        return input.seed.chars().nth(index).unwrap();
    }

    // find what iteration contains index
    let mut step = 0;
    let mut string_len = input.seed.len();
    while string_len <= index {
        string_len += step;
        step += 1;
    }

    step -= 1;

    let index = index - (string_len - step);
    return find_inverse_index(2 * step - index - 2, input);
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
