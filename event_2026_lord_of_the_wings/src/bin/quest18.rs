use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest18/input1.txt").unwrap();
    let parsed = file.lines().map(|line| {
        let mut split = line.split(" y=");
        let x = split.next().unwrap().replace("x=", "").parse::<u32>().unwrap();
        let y = split.next().unwrap().parse::<u32>().unwrap();
        (x, y)
    }).collect::<Vec<_>>();

    let mut part1 = parsed.iter().map(|(x, y)| y).sum::<u32>();

    for i in 0..parsed.len() {
        let x1 = parsed[i];
        'y: for y in 0..x1.1 {
            let height = x1.1 - y;
            for i in i+1..parsed.len() {
                let x2 = parsed[i];
                if x2.1 >= height {
                    part1 += x2.0 - x1.0 - 1;
                    continue 'y;
                }
            }
        }
    }

    println!("Part 1: {}", part1);
}