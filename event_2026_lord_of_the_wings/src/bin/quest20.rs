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

    let file = read_to_string("input/quest20/input3.txt").unwrap();
    let part3 = file.lines()
        .filter(|line| valid_with_repair(&line, 11))
        .map(|line| line.chars().map(cost).sum::<usize>())
        .sum::<usize>();
    let part3 = to_base_11(part3);
    println!("Part 3: {}", part3);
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

fn insert_alter(c: char) -> Vec<char> {
    match c {
        '0' => vec!['8'],
        '1' => vec!['7'],
        '2' => vec![],
        '3' => vec!['9'],
        '4' => vec![],
        '5' => vec!['9', '6'],
        '6' => vec!['8'],
        '7' => vec![],
        '8' => vec![],
        '9' => vec!['8'],
        '-' => vec!['+'],
        '+' => vec![],
        '=' => vec![],
        ' ' => vec![],
        'A' => vec!['8'],
        _ => panic!("Unknown char: {}", c),
    }
}

fn subtract_alter(c: char) -> Vec<char> {
    match c {
        '0' => vec![],
        '1' => vec![],
        '2' => vec![],
        '3' => vec![],
        '4' => vec![],
        '5' => vec![],
        '6' => vec!['5'],
        '7' => vec!['1'],
        '8' => vec!['0', '6', '9', 'A'],
        '9' => vec!['5', '3'],
        '-' => vec![],
        '+' => vec!['-'],
        '=' => vec![],
        ' ' => vec![],
        'A' => vec![],
        _ => panic!("Unknown char: {}", c),
    }
}

fn inplace_alter(c: char) -> Vec<char> {
    match c {
        '0' => vec!['6', '9', 'A'],
        '1' => vec![],
        '2' => vec!['3'],
        '3' => vec!['5', '2'],
        '4' => vec![],
        '5' => vec!['3'],
        '6' => vec!['0', '9', 'A'],
        '7' => vec![],
        '8' => vec![],
        '9' => vec!['6', '0', 'A'],
        '-' => vec![],
        '+' => vec![],
        '=' => vec![],
        ' ' => vec![],
        'A' => vec!['0', '9', '6'],
        _ => panic!("Unknown char: {}", c),
    }
}

fn valid_with_repair(line: &str, base: u32) -> bool {
    if valid(line, base) {
        return true;
    }
    let chars = line.chars().collect::<Vec<_>>();
    for i in 0..chars.len() {
        let replacements = inplace_alter(chars[i]);
        for r in replacements {
            let string = [
                &chars[0..i],
                vec![r].as_slice(),
                &chars[i+1..chars.len()]
            ].into_iter().flatten().collect::<String>();
            if valid(&string, base) {
                return true;
            }
        }

    }

    for i in 0..chars.len() {
        let c1 = chars[i];
        let insert1 = insert_alter(c1);
        let subtract1 = subtract_alter(c1);
        for j in i+1..chars.len() {
            let c2 = chars[j];
            let insert2 = insert_alter(c2);
            let subtract2 = subtract_alter(c2);

            for &i1 in &insert1 {
                for &s2 in &subtract2 {
                    let string = [
                        &chars[0..i],
                        vec![i1].as_slice(),
                        &chars[i+1..j],
                        vec![s2].as_slice(),
                        &chars[j+1..chars.len()]
                    ].into_iter().flatten().collect::<String>();
                    if valid(&string, base) {
                        return true;
                    }
                }
            }

            for &s1 in &subtract1 {
                for &i2 in &insert2 {
                    let string = [
                        &chars[0..i],
                        vec![s1].as_slice(),
                        &chars[i+1..j],
                        vec![i2].as_slice(),
                        &chars[j+1..chars.len()]
                    ].into_iter().flatten().collect::<String>();
                    if valid(&string, base) {
                        return true;
                    }
                }
            }
        }
    }

    false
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
    let s1 = split.next().unwrap();
    let s2 = split.next().unwrap();
    let f1 = i32::from_str_radix(s1, base).unwrap();
    let f2 = i32::from_str_radix(s2, base).unwrap();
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