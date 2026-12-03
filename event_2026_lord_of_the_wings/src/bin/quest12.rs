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

    let file = read_to_string("input/quest12/input3.txt").unwrap();
    let matrix = parse(file);
    let part3 = solve(matrix);
    println!("Part 3: {}", part3);
}

#[derive(PartialEq, Copy, Clone)]
enum Spell {
    BottomY(i32),
    TopY(i32),
    RightX(i32),
    LeftX(i32),
}

fn solve(matrix: HashMap<(usize, usize), char>) -> usize {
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
        for x in 0..=max_x {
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
        let xs = cluster.iter()
            .flat_map(|&(x, _)| vec![Spell::BottomY(x), Spell::TopY(x)])
            .collect::<Vec<Spell>>();
        let ys = cluster.iter()
            .flat_map(|&(_, y)| vec![Spell::RightX(y), Spell::LeftX(y)])
            .collect::<Vec<Spell>>();

        let possible_spells = xs.into_iter().chain(ys.into_iter())
            .collect::<Vec<_>>();

        let mut remaining = cluster;

        let mut cast_spells = Vec::new();

        while !remaining.is_empty() {
            let chosen_spell = possible_spells.iter()
                .filter(|spell| !cast_spells.contains(spell))
                .max_by_key(|&&spell| hit(&remaining, spell).len())
                .unwrap();
            cast_spells.push(chosen_spell);

            let hits = hit(&remaining, *chosen_spell);

            remaining = remaining.into_iter()
                .filter(|xy| !hits.contains(xy))
                .collect();
        }

        spells += cast_spells.len();
    }

    spells
}

fn hit(cluster: &Vec<(i32, i32)>, spell: Spell) -> Vec<(i32, i32)> {
    let xy = match spell {
        Spell::RightX(y) => cluster.iter()
            .filter(|&&(_, y2)| y2 == y)
            .max_by_key(|&(x, _)| x),
        Spell::LeftX(y) => cluster.iter()
            .filter(|&&(_, y2)| y2 == y)
            .min_by_key(|&(x, _)| x),
        Spell::TopY(x) => cluster.iter()
            .filter(|&&(x2, _)| x2 == x)
            .min_by_key(|&(_, y)| y),
        Spell::BottomY(x) => cluster.iter()
            .filter(|&&(x2, _)| x2 == x)
            .max_by_key(|&(_, y)| y),
    };

    if xy.is_none() {
        return vec![];
    }

    let &(mut x, mut y) = xy.unwrap();

    let mut result = vec![(x, y)];

    loop {
        let next = match spell {
            Spell::RightX(_) => (x - 1, y),
            Spell::LeftX(_) => (x + 1, y),
            Spell::BottomY(_) => (x, y - 1),
            Spell::TopY(_) => (x, y + 1),
        };
        if !cluster.contains(&next) {
            break;
        }
        result.push(next);
        (x, y) = next;
    }

    result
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