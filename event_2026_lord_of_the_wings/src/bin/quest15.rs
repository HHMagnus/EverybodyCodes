use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest15/input1.txt").unwrap();
    let matrix = parse(file);
    let part1 = part1(&matrix);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest15/input2.txt").unwrap();
    let matrix = parse(file);
    let part2 = part2and3(&matrix, 2026);
    println!("Part 2: {}", part2);

    let file = read_to_string("input/quest15/input3.txt").unwrap();
    let matrix = parse(file);
    let part3 = part2and3(&matrix, 202620262026);
    println!("Part 3: {}", part3);
}

fn part1(matrix: &Vec<Vec<char>>) -> usize {
    let s = matrix.iter()
        .enumerate()
        .find(|(_, line)| line.contains(&'S'))
        .unwrap().0;
    let start = (1, s);
    let start_last = (0, s);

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

    let length = bfs(&matrix, start, start_last, &targets);
    let mut length_map = HashMap::new();
    length_map.insert((start, start_last), length);

    let mut queue = BinaryHeap::new();
    queue.push((Reverse(1), start, start_last, BTreeSet::new()));

    let mut visited = HashSet::new();

    while let Some((Reverse(cost), curr, last, hits)) = queue.pop() {
        let visited_key = (hits.clone(), curr, last);
        if visited.contains(&visited_key) {
            continue;
        }
        visited.insert(visited_key);
        if curr == end {
            if hits.len() != targets.len() {
                continue;
            }
            return cost;
        }

        let length = length_map.entry((curr, last))
            .or_insert_with(|| bfs(&matrix, curr, last, &targets));

        for &target in &targets {
            if hits.contains(&target) {
                continue;
            }
            for (_, lengths) in length.iter().filter(|((curr, _), _)| *curr == target) {
                for (last, path, _) in lengths {
                    let mut hits = hits.clone();
                    hits.insert(target);
                    queue.push((Reverse(path + cost), target, *last, hits));
                }
            }
        }
    }

    panic!("No solution found");
}

fn parse(file: String) -> Vec<Vec<char>> {
    file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn bfs(matrix: &Vec<Vec<char>>, start: (usize, usize), last: (usize, usize), targets: &Vec<(usize, usize)>) -> HashMap<((usize, usize), (usize, usize)), Vec<((usize, usize), usize, usize)>> {
    let mut length: HashMap<_, Vec<((usize, usize), usize, usize)>> = HashMap::new();

    let mut queue = VecDeque::new();
    queue.push_back((start, last, 0, 0));
    let mut visited = HashSet::new();

    while let Some(((x, y), last, len, mut sulphur)) = queue.pop_front() {
        let curr = (x, y);
        let key = (curr, last);
        if targets.contains(&curr) && !(curr == start && len == 0) {
            if length.contains_key(&key) {
                continue;
            }
            sulphur += 1;
            length.entry(key).or_default().push((last, len, sulphur));
        }

        if matrix[y][x] == 'E' {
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
            .filter(|&xy| last != xy)
            .for_each(|(x, y)| {
                if visited.insert(((x, y), curr)) {
                    queue.push_back(((x, y), curr, len + 1, sulphur));
                }
            })
    }

    length
}

fn part2and3(matrix: &Vec<Vec<char>>, needed: usize) -> usize {
    let s = matrix.iter()
        .enumerate()
        .find(|(_, line)| line.contains(&'S'))
        .unwrap().0;
    let start = (1, s);
    let start_last = (0, s);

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

    let length = bfs(&matrix, start, start_last, &targets);
    let mut length_map = HashMap::new();
    length_map.insert((start, start_last), length);

    let mut queue = BinaryHeap::new();
    queue.push((Reverse(1), start, start_last, 0));

    let mut visited = HashSet::new();

    while let Some((Reverse(cost), curr, last, sulphur)) = queue.pop() {
        let visited_key = (sulphur, curr, last);
        if visited.contains(&visited_key) {
            continue;
        }
        visited.insert(visited_key);
        if curr == end {
            if sulphur <= needed {
                continue;
            }
            return cost;
        }

        let length = length_map.entry((curr, last))
            .or_insert_with(|| bfs(&matrix, curr, last, &targets));

        for &target in &targets {
            for (_, lengths) in length.iter().filter(|((curr, _), _)| *curr == target) {
                for (last, path, _) in lengths {
                    queue.push((Reverse(path + cost), target, *last, sulphur+1));
                }
            }
        }
    }

    panic!("No solution found");
}