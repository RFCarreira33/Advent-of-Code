use std::time::Instant;

fn parse_input() -> Vec<Vec<bool>> {
    std::fs::read_to_string("input.txt")
        .expect("Error reading file")
        .split_whitespace()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn get_points(input: &Vec<Vec<bool>>) -> Vec<(i32, i32)> {
    let mut points = Vec::new();

    input.iter().enumerate().for_each(|(x, row)| {
        row.iter().enumerate().for_each(|(y, val)| {
            if *val {
                points.push((x as i32, y as i32));
            }
        });
    });

    points
}

fn is_off_limits(limit: &i32, x: &i32, y: &i32) -> bool {
    if *x < 0 || *y < 0 || x >= limit || y >= limit {
        return true;
    }
    false
}

fn part1(input: &Vec<Vec<bool>>) -> i32 {
    let mut total = 0;
    let limit = input.len() - 1;

    input.iter().enumerate().take(limit).for_each(|(x, line)| {
        line.iter().enumerate().take(limit).for_each(|(ly, lc)| {
            if !lc || ly > limit {
                return;
            }

            line.iter()
                .skip(ly + 1)
                .enumerate()
                .for_each(|(mut ry, rc)| {
                    if !rc {
                        return;
                    }

                    ry += ly + 1;

                    let bx = x + (ry - ly);

                    if bx > limit {
                        return;
                    }

                    if input[bx][ly] && input[bx][ry] {
                        total += 1;
                    }
                });
        });
    });

    total
}

fn part2(input: &Vec<Vec<bool>>) -> i32 {
    let mut total = 0;
    let points = get_points(&input);
    let limit = input.len() as i32;

    points.iter().enumerate().for_each(|(i, (x1, y1))| {
        points.iter().skip(i + 1).for_each(|(x2, y2)| {
            if x1 > x2 || (x1 == x2 && y1 > y2) {
                return;
            }

            let dif_x = x2 - x1;
            let dif_y = y2 - y1;

            // to solve p1 with same code
            // if dif_y != 0 && dif_x != 0 {
            //     return;
            // }

            let nx1 = x1 - dif_y;
            let ny1 = y1 + dif_x;

            let nx2 = x2 - dif_y;
            let ny2 = y2 + dif_x;

            if is_off_limits(&limit, &nx1, &ny1) || is_off_limits(&limit, &nx2, &ny2) {
                return;
            }

            if input[nx1 as usize][ny1 as usize] && input[nx2 as usize][ny2 as usize] {
                total += 1;
            }
        });
    });

    total / 2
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
