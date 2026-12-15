use std::collections::{BTreeSet, VecDeque};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest17/input1.txt").unwrap();
    let matrix = file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let part1 = part1(matrix);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest17/input2.txt").unwrap();
    let matrix = file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let part2 = edge_len((0, 0), &matrix, &mut BTreeSet::new());
    println!("Part 2: {}", part2);
}

fn edge_len((x, y): (usize, usize), matrix: &Vec<Vec<char>>, visited: &mut BTreeSet<(usize, usize)>) -> i32 {
    if matrix[y][x] == '.' { return 1; }

    if !visited.insert((x, y)) {
        return 0;
    }

    let mut curr = 0;

    if x > 0 {
        curr += edge_len((x - 1, y), matrix, visited);
    } else {
        curr += 1;
    }

    if y > 0 {
        curr += edge_len((x, y - 1), matrix, visited);
    } else {
        curr += 1;
    }

    let max_x = matrix[y].len() - 1;
    if x < max_x {
        curr += edge_len((x + 1, y), matrix, visited);
    } else {
        curr += 1;
    }

    let max_y = matrix.len() - 1;
    if y < max_y {
        curr += edge_len((x, y + 1), matrix, visited);
    } else {
        curr += 1;
    }

    curr
}

fn part1(matrix: Vec<Vec<char>>) -> i32 {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_front(((0, 0), 0));

    let max_y = matrix.len() - 1;
    let max_x = matrix[0].len() - 1;

    while let Some(((x, y), len)) = queue.pop_front() {
        if x == max_x && y == max_y {
            return len;
        }
        if matrix[y][x] == '.' {
            continue;
        }
        if !visited.insert((x, y)) {
            continue;
        }

        if x > 0 {
            queue.push_back(((x - 1, y), len + 1));
        }

        if y > 0 {
            queue.push_back(((x, y - 1), len + 1));
        }

        if x < max_x {
            queue.push_back(((x + 1, y), len + 1));
        }

        if y < max_y {
            queue.push_back(((x, y + 1), len + 1));
        }
    }

    panic!("No solution found!")
}