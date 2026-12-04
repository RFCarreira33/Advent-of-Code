use std::time::Instant;

fn parse_input() -> Vec<Vec<char>> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_whitespace()
        .map(|line| line.chars().collect())
        .collect()
}

fn part1(input: &Vec<Vec<char>>) -> usize {
    let mut total = 0;

    input.iter().for_each(|line| {
        total += line_matchar(&line);
    });

    total
}

fn line_matchar(line: &Vec<char>) -> usize {
    let line_len = line.len();
    let mut end = 1;

    while end < line_len {
        let mut line_copy = line.clone();
        let mut is_matched = true;

        for (i, &c) in line.iter().enumerate() {
            if c == '?' {
                continue;
            }

            let pattern_index = i % end;
            let to_match = line_copy[pattern_index];

            if to_match != c && to_match != '?' {
                is_matched = false;
                end += 1;
                break;
            }

            line_copy[pattern_index] = c;
        }

        if is_matched {
            return end;
        }
    }

    line_len
}

fn part2(input: &Vec<Vec<char>>) -> usize {
    line_matchar(&input.concat())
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
