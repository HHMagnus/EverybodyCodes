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

    let file = read_to_string("input/quest14/input3.txt").unwrap();
    let matrix = parse(file);
    let part3 = part3(matrix);
    println!("Part 3: {}", part3);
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

const FRAME: char = '¤';

fn part2(matrix: Vec<Vec<char>>) -> usize {
    let edges = construct_edge_map(&matrix);

    minimum_spanning_tree(&matrix, &edges)
}

fn construct_edge_map(matrix: &Vec<Vec<char>>) -> HashMap<(char, char), usize> {
    let mut edges: HashMap<(char, char), usize> = HashMap::new();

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
        *edges.entry(pair(curr, FRAME)).or_default() += 1;
        let end = matrix[y][matrix[y].len() - 1];
        *edges.entry(pair(end, FRAME)).or_default() += 1;
    }

    for x in 0..matrix[0].len() {
        let curr = matrix[0][x];
        *edges.entry(pair(curr, FRAME)).or_default() += 1;
        let end = matrix[matrix.len() - 1][x];
        *edges.entry(pair(end, FRAME)).or_default() += 1;
    }
    edges
}

fn minimum_spanning_tree(matrix: &Vec<Vec<char>>, edges: &HashMap<(char, char), usize>) -> usize {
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

        part2 += length;
        connected.insert(c1);
        connected.insert(c2);
    }

    part2
}

fn part3(matrix: Vec<Vec<char>>) -> usize {
    let edges = construct_edge_map(&matrix);

    let nodes = matrix.iter().flatten().cloned()
        .collect::<HashSet<_>>()
        .into_iter().collect::<Vec<_>>();

    let mut part3 = usize::MAX;
    for i in 0..nodes.len() {
        for j in i+1..nodes.len() {
            let c1 = nodes[i];
            let c2 = nodes[j];
            let edges = edges.iter()
                .map(|(&(x, y), &v)| if x != c1 && x != c2 && y != c1 && y != c2 { ((x, y), v) } else { ((x, y), 0) })
                .collect::<HashMap<(char, char), usize>>();
            part3 = part3.min(minimum_spanning_tree(&matrix, &edges));
        }
    }

    part3
}