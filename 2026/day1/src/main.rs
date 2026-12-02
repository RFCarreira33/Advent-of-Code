fn parse_input() -> Vec<usize> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_whitespace()
        .map(|line| line.parse::<usize>().unwrap())
        .collect()
}

fn part1(input: Vec<usize>) -> usize {
    let mut map: [usize; 1000] = [0; 1000];

    input.iter().for_each(|&id| {
        map[id] += 1;
    });

    let mut top: Vec<(usize, usize)> = map
        .iter()
        .enumerate()
        .take(3)
        .map(|(id, &count)| (id, count))
        .collect();

    for (id, &count) in map.iter().enumerate().skip(3) {
        if count > top[0].1 {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = (id, count);
        } else if count > top[1].1 {
            top[2] = top[1];
            top[1] = (id, count);
        } else if count > top[2].1 {
            top[2] = (id, count);
        }
    }

    top[0].0 * top[1].0 * top[2].0
}

fn part2(input: Vec<usize>) -> usize {
    let mut map: [usize; 1000] = [0; 1000];

    input.iter().for_each(|&id| {
        map[id] += 1;
    });

    let mut top = [(0usize, usize::MAX); 3];

    for (id, &count) in map.iter().enumerate() {
        if count == 0 {
            continue;
        }

        if count < top[0].1 {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = (id, count);
        } else if count < top[1].1 {
            top[2] = top[1];
            top[1] = top[0];
            top[1] = (id, count);
        } else if count < top[2].1 {
            top[2] = (id, count);
        }
    }

    top[0].0 * top[1].0 * top[2].0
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
