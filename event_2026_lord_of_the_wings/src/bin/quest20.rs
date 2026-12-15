use std::fs::read_to_string;
use std::str::Split;

fn main() {
    let file = read_to_string("input/quest20/input1.txt").unwrap();
    let part1 = file.lines()
        .filter(|line| valid(&line, 10))
        .map(|line| line.chars().map(cost).sum::<usize>())
        .sum::<usize>();
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest20/input2.txt").unwrap();
    let part2 = file.lines()
        .filter(|line| valid(&line, 11))
        .map(|line| line.chars().map(cost).sum::<usize>())
        .sum::<usize>();
    let part2 = to_base_11(part2);
    println!("Part 2: {}", part2);
}

fn to_base_11(mut n: usize) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut digits = Vec::new();
    while n > 0 {
        let d = (n % 11) as u32;
        digits.push(char::from_digit(d, 11).unwrap());
        n /= 11;
    }
    digits.iter().rev().collect()
}


fn valid(line: &str, base: u32) -> bool {
    let mut split = line.split(" = ");
    num(split.next().unwrap(), base) == num(split.next().unwrap(), base)
}

fn num(line_split: &str, base: u32) -> i32 {
    if line_split.contains("-") {
        let split = line_split.split(" - ");
        let nums = nums(split, base);
        nums[0] - nums[1]
    } else {
        let split = line_split.split(" + ");
        let nums = nums(split, base);
        nums[0] + nums[1]
    }
}

fn nums(mut split: Split<&str>, base: u32) -> [i32; 2] {
    let f1 = i32::from_str_radix(split.next().unwrap(), base).unwrap();
    let f2 = i32::from_str_radix(split.next().unwrap(), base).unwrap();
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
        'A' => 6,
        _ => panic!("Unknown char: {}", c),
    }
}