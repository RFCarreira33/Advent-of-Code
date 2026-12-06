use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};

fn parse_input() -> HashMap<i32, HashSet<i32>> {
    let mut instructions: HashMap<i32, HashSet<i32>> = HashMap::new();
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_whitespace()
        .for_each(|line| {
            let parts = line.split("-").collect::<Vec<&str>>();
            let key = parts[0].parse::<i32>().unwrap();

            parts[1].split(",").for_each(|v| {
                let number = v.parse::<i32>().unwrap();
                if number == key {
                    return;
                }

                instructions
                    .entry(key)
                    .or_insert_with(HashSet::new)
                    .insert(number);

                instructions
                    .entry(number)
                    .or_insert_with(HashSet::new)
                    .insert(key);
            });
        });

    instructions
}

fn part1(input: &HashMap<i32, HashSet<i32>>) -> i32 {
    let side_len = input.len().isqrt() as i32;
    let positions = prepare_position_map(input, side_len);
    let middle = (side_len - 1) / 2;
    positions
        .iter()
        .find(|(_, pos)| pos.0 == middle && pos.1 == middle)
        .map(|(id, _)| *id)
        .unwrap()
}

fn part2(input: &HashMap<i32, HashSet<i32>>) -> i32 {
    let side_len = input.len().isqrt() as i32;
    let positions = prepare_position_map(input, side_len);

    let target: HashMap<i32, (i32, i32)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    for t in 0..8 {
        let (x, y) = positions[&1];
        let (tx, ty) = transform(x, y, t);

        let dx = target[&1].0 - tx;
        let dy = target[&1].1 - ty;

        let matches = target.iter().all(|(id, &(target_x, target_y))| {
            let (x, y) = positions[id];
            let (x, y) = transform(x, y, t);

            x + dx == target_x && y + dy == target_y
        });

        if matches {
            let (x, y) = positions.get(&2026).unwrap();
            let (x, y) = transform(*x, *y, t);
            println!("2026 at {}, {}", x + dx, y + dy);
            break;
        }
    }

    0
}

fn prepare_position_map(
    input: &HashMap<i32, HashSet<i32>>,
    side_len: i32,
) -> HashMap<i32, (i32, i32)> {
    let corners = input
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect::<Vec<i32>>();

    let corner_1_offsets = bfs(corners[0], &input);
    let next_corners: Vec<i32> = corner_1_offsets
        .iter()
        .filter(|(id, depth)| **depth == side_len - 1 && corners.contains(&id))
        .map(|(id, _)| *id)
        .collect();

    let oposite_corner_offsets = bfs(next_corners[0], &input);
    let mut positions: HashMap<i32, (i32, i32)> = HashMap::new();

    input.keys().into_iter().for_each(|id| {
        let offset_1 = corner_1_offsets.get(&id).unwrap();
        let offset_2 = oposite_corner_offsets.get(&id).unwrap();

        positions.insert(
            *id,
            (
                (offset_1 - offset_2 + side_len - 1) / 2,
                (offset_1 + offset_2 - side_len + 1) / 2,
            ),
        );
    });

    positions
}

fn transform(a: i32, b: i32, t: usize) -> (i32, i32) {
    match t {
        0 => (a, b),
        1 => (-a, b),
        2 => (-a, -b),
        3 => (a, -b),
        4 => (b, a),
        5 => (-b, a),
        6 => (-b, -a),
        7 => (b, -a),
        _ => unreachable!(),
    }
}

fn bfs(start: i32, input: &HashMap<i32, HashSet<i32>>) -> HashMap<i32, i32> {
    let mut explored: HashMap<i32, i32> = HashMap::from([(start, 0)]);
    let mut queue: VecDeque<i32> = VecDeque::from([start]);

    while let Some(id) = queue.pop_back() {
        input.get(&id).unwrap().iter().for_each(|v| {
            if explored.contains_key(&v) {
                return;
            }

            explored.insert(v.clone(), explored.get(&id).unwrap() + 1);
            queue.push_front(*v);
        });
    }

    return explored;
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
