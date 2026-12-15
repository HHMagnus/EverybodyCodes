use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest19/input1.txt").unwrap();
    let grids = parse(file);
    let part1 = solve(&grids, |id| id);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest19/input2.txt").unwrap();
    let grids = parse(file);
    let part2 = part2(&grids);
    println!("Part 2: {}", part2);

    let file = read_to_string("input/quest19/input3.txt").unwrap();
    let grid = file.lines().flat_map(|line|
        line.chars())
        .collect::<Vec<_>>();
    let part3 = part3(grid);
    println!("Part 3: {}", part3);
}

fn part3(grid: Vec<char>) -> usize {
    let mut cs = 0;
    let mut ms = 0;
    let mut ys = 0;
    let mut ks = 0;
    for c in grid {
        match c {
            'C' => cs += 1,
            'M' => ms += 1,
            'Y' => ys += 1,
            'K' => ks += 1,
            x => panic!("Unexpected char: {}", x),
        }
    }

    let sum = cs + ms + ys;
    let third = sum / 3;
    if ks > third {
        let half = (cs + ms + ys) / 2;
        let other_half = if sum % 2 == 0 {
            half
        } else {
            half + 1
        };
        half * other_half * ks
    } else {
        let second_third = if sum % 3 != 0 {
            third + 1
        } else {
            third
        };
        let third_third = if sum % 3 == 2 {
            third + 1
        } else {
            third
        };
        third * second_third * third_third
    }
}

fn part2(grids: &Vec<Vec<Vec<char>>>) -> usize {
    let mut part2 = usize::MIN;
    let colors = vec!['M', 'C', 'Y', 'K'];
    for i in 1..=colors.len() {
        for j in 1..=colors.len() {
            for k in 1..=colors.len() {
                for f in 1..=colors.len() {
                    if i == j || i == k || i == f || j == k || j == f || k == f {
                        continue;
                    }
                    let mapper = |id: char| {
                        let id = id.to_digit(10).unwrap() as usize;
                        match id {
                            1 => colors[i - 1],
                            2 => colors[j - 1],
                            3 => colors[k - 1],
                            4 => colors[f - 1],
                            x => panic!("Unexpected id: {}", x),
                        }
                    };
                    part2 = part2.max(solve(&grids, mapper));
                }
            }
        }
    }
    part2
}

fn parse(file: String) -> Vec<Vec<Vec<char>>> {
    file.split("\n\n")
        .map(|grid| grid.lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn solve(grids: &Vec<Vec<Vec<char>>>, map: impl Fn(char) -> char) -> usize {
    let grid1 = &grids[0];
    let grid2 = &grids[1];

    let mut counts: HashMap<_, usize> = HashMap::new();

    for y in 0..grid1.len() {
        for x in 0..grid1[y].len() {
            let color1 = grid1[y][x];
            let color2 = map(grid2[y][x]);

            let mixed = mix(color1, color2);

            *counts.entry(mixed).or_default() += 1;
        }
    }

    let mut counts = counts.into_values().collect::<Vec<_>>();
    counts.sort();
    counts.reverse();

    let part1 = counts[0] * counts[1] * counts[2];
    part1
}

fn mix(mut a: char, mut b: char) -> char {
    if a == 'K' || b == 'K' {
        return 'K';
    }
    if a == b {
        return a;
    }
    if a > b {
        let c = a;
        a = b;
        b = c;
    }
    if a == 'C' && b == 'M' {
        return 'B';
    }
    if a == 'C' && b == 'Y' {
        return 'G';
    }
    if a == 'M' && b == 'Y' {
        return 'R';
    }
    panic!("Could not mix {} {}", a, b);
}