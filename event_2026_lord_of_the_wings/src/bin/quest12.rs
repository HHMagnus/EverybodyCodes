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

    clusters.iter().map(|c| min_spells(c)).sum()
}

type Spell = (i32, i32);

fn min_spells(cluster: &[(i32, i32)]) -> usize {
    let mut edges = HashMap::new();
    for cell in cluster {
        let mut x = cell.0;
        while cluster.contains(&(x + 1, cell.1)) {
            x += 1;
        }
        let mut y = cell.1;
        while cluster.contains(&(cell.0, y + 1)) {
            y += 1;
        }
        edges.entry((x, cell.1)).or_insert_with(Vec::new).push((cell.0, y));
    }

    let mut matched = HashMap::new();
    let mut count = 0;
    for edge in edges.clone().iter() {
        let mut visited = HashSet::new();
        if try_kuhn(*edge.0, &edges, &mut matched, &mut visited) {
            count += 1;
        }
    }

    count
}

fn try_kuhn(spell: Spell, edges: &HashMap<Spell, Vec<Spell>>, matched: &mut HashMap<Spell, Spell>, visited: &mut HashSet<Spell>) -> bool {
    for edge in edges.get(&spell).unwrap() {
        if visited.contains(edge) {
            continue;
        }
        visited.insert(edge.clone());
        let free = match matched.get(edge).copied() {
            None => true,
            Some(spell) => try_kuhn(spell, edges, matched, visited),
        };
        if free {
            matched.insert(edge.clone(), spell);
            return true;
        }
    }
    false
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