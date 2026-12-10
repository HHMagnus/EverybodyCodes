use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest14/input1.txt").unwrap();
    let matrix = parse(file);
    let part1 = part1(matrix);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest14/input2.txt").unwrap();
    let matrix = parse(file);
    let part2 = part2(matrix);
    println!("Part 2: {}", part2);
}

fn parse(file: String) -> Vec<Vec<char>> {
    file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn part1(matrix: Vec<Vec<char>>) -> usize {
    let mut part1 = matrix.len() * 2 + matrix[0].len() * 2;

    for y in 0..matrix.len() {
        for x in 0..matrix[0].len() {
            if y < matrix.len() - 1 && matrix[y][x] != matrix[y + 1][x] {
                part1 += 1;
            }
            if x < matrix[y].len() - 1 && matrix[y][x] != matrix[y][x + 1] {
                part1 += 1;
            }
        }
    }
    part1
}

fn pair(c1: char, c2: char) -> (char, char) {
    if c1 > c2 {
        (c1, c2)
    } else {
        (c2, c1)
    }
}

fn part2(matrix: Vec<Vec<char>>) -> usize {
    let mut edges: HashMap<(char, char), usize> = HashMap::new();
    let frame = '¤';

    for y in 0..matrix.len() {
        for x in 0..matrix[0].len() {
            let curr = matrix[y][x];
            if y < matrix.len() - 1 {
                let next = matrix[y + 1][x];
                if curr != next {
                    let pair = pair(curr, next);
                    *edges.entry(pair).or_default() += 1;
                }
            }
            if x < matrix[y].len() - 1 {
                let next = matrix[y][x + 1];
                if curr != next {
                    let pair = pair(curr, next);
                    *edges.entry(pair).or_default() += 1;
                }
            }
        }
    }

    for y in 0..matrix.len() {
        let curr = matrix[y][0];
        *edges.entry(pair(curr, frame)).or_default() += 1;
        let end = matrix[y][matrix[y].len() - 1];
        *edges.entry(pair(end, frame)).or_default() += 1;
    }

    for x in 0..matrix[0].len() {
        let curr = matrix[0][x];
        *edges.entry(pair(curr, frame)).or_default() += 1;
        let end = matrix[matrix.len() - 1][x];
        *edges.entry(pair(end, frame)).or_default() += 1;
    }

    let mut part2 = 0;
    let mut connected = HashSet::new();
    connected.insert(matrix[0][0]);

    let size = matrix.iter().flatten().collect::<HashSet<_>>().len() + 1;

    while connected.len() != size {
        let (&(c1, c2), &length) = edges.iter()
            .filter(|((c1, c2), _)| !(connected.contains(c1) && connected.contains(c2)))
            .filter(|((c1, c2), _)| connected.contains(c1) || connected.contains(c2))
            .min_by_key(|&(_, v)| *v)
            .unwrap();

        println!("{}-{} {}", c1, c2, length);

        part2 += length;
        connected.insert(c1);
        connected.insert(c2);
    }

    part2
}
