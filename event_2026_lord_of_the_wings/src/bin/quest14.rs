use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};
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

fn part2(matrix: Vec<Vec<char>>) -> usize {
    let mut edges = BinaryHeap::new();

    for y in 0..matrix.len() {
        for x in 0..matrix[0].len() {
            let curr = matrix[y][x];
            if y < matrix.len() - 1 {
                let next = matrix[y + 1][x];
                if curr != next {
                    let previously_counted = x > 0 && matrix[y][x-1] == curr && matrix[y+1][x-1] == next;
                    if !previously_counted {
                        let mut length = 1;
                        while x+length < matrix[y].len() && matrix[y][x+length] == curr && matrix[y+1][x+length] == next {
                            length += 1;
                        }
                        edges.push((Reverse(length), curr, next));
                    }
                }

            }
            if x < matrix[y].len() - 1 {
                let next = matrix[y][x + 1];
                if curr != next {
                    let previously_counted = y > 0 && matrix[y-1][x] == curr && matrix[y-1][x+1] == next;
                    if !previously_counted {
                        let mut length = 1;
                        while y+length < matrix.len() && matrix[y+length][x] == curr && matrix[y+length][x+1] == next {
                            length += 1;
                        }
                        edges.push((Reverse(length), curr, next));
                    }
                }
            }
        }
    }

    // Sides
    for y in 0..matrix.len() {
        let end = matrix[y].len()-1;
        let curr = matrix[y][0];
        let next = matrix[y][end];
        if curr == next {
            continue;
        }

        if y > 0 && matrix[y-1][0] == curr && matrix[y-1][end] == next {
            continue;
        }

        let mut length = 1;
        while y+length < matrix.len() && matrix[y+length][0] == curr && matrix[y+length][end] == next {
            length += 1;
        }
        edges.push((Reverse(length), curr, next));
    }

    for x in 0..matrix[0].len() {
        let end = matrix.len()-1;
        let curr = matrix[0][x];
        let next = matrix[end][x];
        if curr == next {
            continue;
        }

        if x > 0 && matrix[0][x-1] == curr && matrix[end][x-1] == next {
            continue;
        }

        let mut length = 1;
        while x+length < matrix[0].len() && matrix[0][x+length] == curr && matrix[end][x+length] == next {
            length += 1;
        }
        edges.push((Reverse(length), curr, next));
    }

    println!("{:?}", edges);

    let mut part2 = 0;
    let mut connected = HashSet::new();

    while let Some((Reverse(length), curr, next)) = edges.pop() {
        if is_connected(&connected, curr, next) {
            continue;
        }

        println!("{}-{} {}", curr, next, length);

        part2 += length;
        connected.insert((curr, next));
    }

    part2
}

fn is_connected(connected: &HashSet<(char, char)>, curr: char, target: char) -> bool {
    let mut queue = VecDeque::new();
    queue.push_back(curr);
    let mut visited = HashSet::new();
    visited.insert(curr);

    while let Some(next) = queue.pop_front() {
        if next == target {
            return true;
        }
        connected.iter()
            .filter(|&&(x, y)| x == next || y == next)
            .map(|&(x, y)| if x == next { y } else { x })
            .for_each(|x| {
                if visited.insert(x) {
                    queue.push_back(x);
                }
            });
    }
    false
}