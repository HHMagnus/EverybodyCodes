use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest12/input1.txt").unwrap();
    let matrix = parse(file);
    let part1 = solve(matrix);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest12/input2.txt").unwrap();
    let matrix = parse(file);
    let part2 = solve(matrix);
    println!("Part 2: {}", part2);
}

fn solve(matrix: HashMap<(usize, usize), char>) -> i32 {
    let max_y = matrix.iter()
        .map(|line| line.0.1)
        .max()
        .unwrap();
    let max_x = matrix.iter()
        .map(|line| line.0.0)
        .max()
        .unwrap();

    let mut clusters = HashSet::new();
    let mut visited = HashSet::new();

    for y in 0..=max_y {
        for x in 0..max_x {
            if matrix[&(x, y)] != '#' {
                continue;
            }
            let (x, y) = (x as i32, y as i32);
            if visited.contains(&(x, y)) {
                continue;
            }

            let mut cluster = vec![(x, y)];
            visited.insert((x, y));
            let mut next = 0;

            while let Some(&(x, y)) = cluster.get(next) {
                [
                    (x + 1, y),
                    (x - 1, y),
                    (x, y + 1),
                    (x, y - 1)
                ].into_iter().for_each(|(x, y)| {
                    if x < 0 || x > max_x as i32 || y < 0 || y > max_y as i32 {
                        return;
                    }
                    if matrix[&(x as usize, y as usize)] != '#' {
                        return;
                    }
                    if !visited.contains(&(x, y)) {
                        visited.insert((x, y));
                        cluster.push((x, y));
                    }
                });
                next += 1;
            }

            clusters.insert(cluster);
        }
    }

    let mut spells = 0;

    for cluster in clusters {
        let top_right_x = cluster
            .iter()
            .min_by_key(|(x, _)| x)
            .unwrap()
            .0;
        let top_right_y = cluster
            .iter()
            .filter(|(x, _)| *x == top_right_x)
            .min_by_key(|(_, y)| y)
            .unwrap()
            .1;
        let mut top_right_x2 = top_right_x;
        while cluster.contains(&(top_right_x2 + 1, top_right_y)) {
            top_right_x2 += 1;
        }
        let mut top_right_y2 = top_right_y;
        while cluster.contains(&(top_right_x, top_right_y2 + 1))
            && cluster.contains(&(top_right_x2, top_right_y2 + 1)) {
            top_right_y2 += 1;
        }

        let bottom_left_y = cluster
            .iter()
            .max_by_key(|(_, y)| y)
            .unwrap()
            .1;
        let bottom_left_x = cluster
            .iter()
            .filter(|(_, y)| *y == bottom_left_y)
            .max_by_key(|(x, _)| x)
            .unwrap()
            .0;
        let mut bottom_left_y2 = bottom_left_y;
        while cluster.contains(&(bottom_left_x, bottom_left_y2 - 1)) {
            bottom_left_y2 -= 1;
        }
        let mut bottom_left_x2 = bottom_left_x;
        while cluster.contains(&(bottom_left_x2 - 1, bottom_left_y))
            && cluster.contains(&(bottom_left_x2 - 1, bottom_left_y2)){
            bottom_left_x2 -= 1;
        }

        spells += spells_required(&cluster, ((top_right_x, top_right_y), (top_right_x2, top_right_y2)))
            .min(spells_required(&cluster, ((bottom_left_x2, bottom_left_y2), (bottom_left_x, bottom_left_y))));

        // println!("(({}, {}), ({}, {})), (({}, {}), ({}, {}))", top_right_x, top_right_y, top_right_x2, top_right_y2, bottom_left_x, bottom_left_y, bottom_left_x2, bottom_left_y2);
    }

    spells
}

fn spells_required(cluster: &Vec<(i32, i32)>, ((x, y), (x2, y2)): ((i32, i32), (i32, i32))) -> i32 {
    let square = (x2 - x + 1)
        .min(y2 - y + 1);

    let missing = cluster.iter()
        .filter(|&&(ox, oy)| ox < x || ox > x2 || oy < y || oy > y2)
        .collect::<Vec<_>>();

    if missing.is_empty() {
        return square;
    }

    let min_x = missing.iter().map(|&(x, _)| x).min().unwrap();
    let min_y = missing.iter().map(|&(_, y)| y).min().unwrap();
    let max_x = missing.iter().map(|&(x, _)| x).max().unwrap();
    let max_y = missing.iter().map(|&(_, y)| y).max().unwrap();

    let remaining = (max_x - min_x + 1).min(max_y - min_y + 1);

    remaining + square
}

fn parse(file: String) -> HashMap<(usize, usize), char> {
    file.lines()
        .enumerate()
        .flat_map(|(y, line)| line.chars()
            .enumerate()
            .map(move |(x, ch)| ((x, y), ch))
            .collect::<Vec<_>>())
        .collect::<HashMap<_, _>>()
}