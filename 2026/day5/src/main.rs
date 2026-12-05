use std::{collections::VecDeque, time::Instant};

fn parse_input() -> Vec<String> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split(']')
        .filter_map(|s| {
            s.split_once('[')
                .map(|(_, content)| content.trim().to_owned())
        })
        .collect()
}

fn apply_op(op: &str, cur: u32) -> u32 {
    if op == "oct" {
        return format!("{:o}", cur).parse().unwrap();
    }

    if op == "bksp" {
        return cur / 10;
    }

    let first = op.chars().next().unwrap();
    let last = op.chars().last().unwrap();
    let digit = last.to_digit(10).unwrap();

    match op.len() {
        1 => {
            if cur == 0 {
                return digit;
            }

            cur * 10 + digit
        }
        2 => {
            if first == '*' {
                return cur * digit;
            }
            cur / digit
        }
        4 => {
            let res = cur.to_string().replace(first, &digit.to_string());
            res.parse::<u32>().unwrap()
        }
        _ => {
            panic!("its fine")
        }
    }
}

fn keyboard_mash(input: &Vec<String>, numbers: &mut Vec<bool>, max: Option<usize>) {
    let mut queue = VecDeque::<(u32, usize)>::new();
    queue.push_back((0, 0));
    numbers[0] = true;

    while let Some((cur, iteration)) = queue.pop_front() {
        if max.is_some() && iteration >= max.unwrap() {
            return;
        }

        input.iter().for_each(|op| {
            let mut next_number = apply_op(op, cur);

            if next_number > 9999 {
                next_number = cur;
            }

            let index = next_number as usize;
            if numbers[index] {
                return;
            }

            numbers[index] = true;
            queue.push_back((next_number, iteration + 1));
        });
    }
}

fn part1(input: &Vec<String>) -> usize {
    let mut numbers: Vec<bool> = vec![false; 10000];
    keyboard_mash(input, &mut numbers, Some(3));
    numbers
        .iter()
        .enumerate()
        .filter(|(_, v)| **v)
        .map(|(i, _)| i)
        .sum()
}

fn part2(input: &Vec<String>) -> usize {
    let mut numbers: Vec<bool> = vec![false; 10000];
    keyboard_mash(input, &mut numbers, None);
    numbers
        .iter()
        .enumerate()
        .filter(|(_, v)| **v)
        .map(|(i, _)| i)
        .sum()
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
            println!("Part 1: {}", part1(&input));
        }
        "2" => {
            println!("Part 2: {}", part2(&input));
        }
        _ => println!("Invalid argument. Please use 1 or 2"),
    }
    println!("{:?}", now.elapsed());
}
