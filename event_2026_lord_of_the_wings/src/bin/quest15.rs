use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest15/input1.txt").unwrap();
    let matrix = file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let s = matrix.iter()
        .enumerate()
        .find(|(_, line)| line.contains(&'S'))
        .unwrap().0;
    let start = (1, s);

    let targets = matrix.iter()
        .enumerate()
        .flat_map(|(y, line)| {
            line.iter()
                .enumerate()
                .filter(|(_, c)| **c == '@' || **c == 'E')
                .map(move |(x, _)| (x, y))
        }).collect::<Vec<(usize, usize)>>();

    let end = targets
        .iter().find(|&&(x, y)| matrix[y][x] == 'E')
        .unwrap().clone();

    let length = bfs(&matrix, start, &targets);
    let mut length_map = HashMap::new();
    length_map.insert(start, length);

    let mut queue = BinaryHeap::new();
    queue.push((Reverse(1), start, BTreeSet::new()));

    let mut visited = HashSet::new();

    while let Some((Reverse(cost), curr, hits)) = queue.pop() {
        let visited_key = (hits.clone(), curr);
        if visited.contains(&visited_key) {
            continue;
        }
        visited.insert(visited_key);
        if curr == end {
            println!("End: {} - {}/{}", cost, hits.len(), targets.len());
            if hits.len() != targets.len() {
                continue;
            }
            println!("Part 1: {}", cost);
            break;
        }

        let length = length_map.entry(curr)
            .or_insert_with(|| bfs(&matrix, curr, &targets));

        for &target in &targets {
            if hits.contains(&target) {
                continue;
            }
            if let Some(&path) = length.get(&target) {
                let mut hits = hits.clone();
                hits.insert(target);
                queue.push((Reverse(path+cost), target, hits));
            }
        }
    }
}

fn bfs(matrix: &Vec<Vec<char>>, start: (usize, usize), targets: &Vec<(usize, usize)>) -> HashMap<(usize, usize), i32> {
    let mut length = HashMap::new();

    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    let mut visited = HashSet::new();
    visited.insert(start);

    while let Some(((x, y), len)) = queue.pop_front() {
        if targets.contains(&(x, y)) && (x, y) != start {
            length.insert((x, y), len);
            continue;
        }

        if matrix[y][x] == 'S' {
            continue;
        }

        [
            (x + 1, y),
            (x - 1, y),
            (x, y + 1),
            (x, y - 1),
        ].into_iter()
            .filter(|&(x, y)| matrix[y][x] != '#')
            .for_each(|(x, y)| {
                if visited.insert((x, y)) {
                    queue.push_back(((x, y), len + 1))
                }
            })
    }
    length
}