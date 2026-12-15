use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest18/input1.txt").unwrap();
    let parsed = parse(file);
    let part1 = solve(parsed);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest18/input2.txt").unwrap();
    let parsed = parse(file);
    let part2 = solve(parsed);
    println!("Part 2: {}", part2);

    let file = read_to_string("input/quest18/input3.txt").unwrap();
    let parsed = parse(file);
    let part3 = solve(parsed);
    println!("Part 3: {}", part3);
}

fn parse(file: String) -> Vec<(u64, u64, u64)> {
    file.lines().map(|line| {
        let mut split = line.split(" ");
        let x = split.next().unwrap().replace("x=", "").parse::<u64>().unwrap();
        let y = split.next().unwrap().replace("y=", "").parse::<u64>().unwrap();
        let width = split.next().map(|x| {
            x.replace("width=", "").parse::<u64>().unwrap()
        }).unwrap_or(1);
        (x, y, width)
    }).collect::<Vec<_>>()
}

fn solve(parsed: Vec<(u64, u64, u64)>) -> u64 {
    let mut result = parsed.iter().map(|(_, y, width)| y * width).sum::<u64>();
    'outer: for i in 0..parsed.len() {
        let x1 = parsed[i];
        let mut height = 0;
        while height < x1.1 {
            for i in i + 1..parsed.len() {
                let x2 = parsed[i];
                if x2.1 > height {
                    let remaining = (x1.1 - height).min(x2.1 - height);
                    result += (x2.0 - x1.0 - x1.2) * remaining;
                    height += remaining;
                    continue;
                }
            }
            continue 'outer;
        }
    }
    result
}