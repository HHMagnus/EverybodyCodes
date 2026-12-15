use std::fs::read_to_string;
use std::str::Split;

fn main() {
    let file = read_to_string("input/quest20/input1.txt").unwrap();
    let part1 = file.lines()
        .filter(|line| valid(&line))
        .map(|line| line.chars().map(cost).sum::<usize>())
        .sum::<usize>();
    println!("Part 1: {}", part1);
}

fn valid(line: &str) -> bool {
    let mut split = line.split(" = ");
    num(split.next().unwrap()) == num(split.next().unwrap())
}

fn num(line_split: &str) -> i32 {
    if line_split.contains("-") {
        let split = line_split.split(" - ");
        let nums = nums(split);
        nums[0] - nums[1]
    } else {
        let split = line_split.split(" + ");
        let nums = nums(split);
        nums[0] + nums[1]
    }
}

fn nums(mut split: Split<&str>) -> [i32; 2] {
    let f1 = split.next().unwrap().parse::<i32>().unwrap();
    let f2 = split.next().unwrap().parse::<i32>().unwrap();
    [f1, f2]
}

fn cost(c: char) -> usize {
    match c {
        '0' => 6,
        '1' => 2,
        '2' => 5,
        '3' => 5,
        '4' => 4,
        '5' => 5,
        '6' => 6,
        '7' => 3,
        '8' => 7,
        '9' => 6,
        '-' => 1,
        '+' => 2,
        '=' => 2,
        ' ' => 0,
        _ => panic!("Unknown char: {}", c),
    }
}