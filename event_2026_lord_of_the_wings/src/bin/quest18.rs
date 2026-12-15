use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest18/input1.txt").unwrap();
    let parsed = file.lines().map(|line| {
        let mut split = line.split(" y=");
        let x = split.next().unwrap().replace("x=", "").parse::<u32>().unwrap();
        let y = split.next().unwrap().parse::<u32>().unwrap();
        (x, y, 1)
    }).collect::<Vec<_>>();

    let mut part1 = parsed.iter().map(|(_, y, _)| y).sum::<u32>();

    part1 += fills(parsed);

    println!("Part 1: {}", part1);


    let file = read_to_string("input/quest18/input2.txt").unwrap();
    let parsed = file.lines().map(|line| {
        let mut split = line.split(" ");
        let x = split.next().unwrap().replace("x=", "").parse::<u32>().unwrap();
        let y = split.next().unwrap().replace("y=", "").parse::<u32>().unwrap();
        let width = split.next().unwrap().replace("width=", "").parse::<u32>().unwrap();
        (x, y, width)
    }).collect::<Vec<_>>();

    let mut part2 = parsed.iter().map(|(_, y, width)| y * width).sum::<u32>();

    part2 += fills(parsed);

    println!("Part 1: {}", part2);
}

fn fills(parsed: Vec<(u32, u32, u32)>) -> u32 {
    let mut result = 0;
    for i in 0..parsed.len() {
        let x1 = parsed[i];
        'y: for y in 0..x1.1 {
            let height = x1.1 - y;
            for i in i + 1..parsed.len() {
                let x2 = parsed[i];
                if x2.1 >= height {
                    result += x2.0 - x1.0 - x1.2;
                    continue 'y;
                }
            }
        }
    }
    result
}