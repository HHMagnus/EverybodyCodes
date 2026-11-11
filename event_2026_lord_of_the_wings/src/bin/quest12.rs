use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest12/input1.txt").unwrap();

    let matrix = file.lines()
        .enumerate()
        .flat_map(|(y, line)| line.chars()
            .enumerate()
            .map(move |(x, ch)| ((x, y), ch))
            .collect::<Vec<_>>())
        .collect::<HashMap<_, _>>();

    let max_y = matrix.iter()
        .map(|line| line.0.1)
        .max()
        .unwrap();
    let max_x = matrix.iter()
        .map(|line| line.0.0)
        .max()
        .unwrap();

    let mut part1 = 0;
    let mut square_fills = HashSet::new();

    for y in 0..=max_y {
        for x in 0..max_x {
            if square_fills.contains(&(x, y)) {
                continue;
            }
            if matrix[&(x, y)] == '#' {
                let mut list = vec![(x, y)];
                let mut width = 1;
                let mut height = 1;
                let (mut x, mut y) = (x, y);
                while matrix.get(&(x+1, y)) == Some(&'#') {
                    width += 1;
                    x += 1;
                    list.push((x, y));
                }
                let mut x_list = list.clone();
                while matrix.get(&(x, y+1)) == Some(&'#') {
                    height += 1;
                    y += 1;
                    let new_x_list = x_list.clone()
                        .into_iter()
                        .map(|(x, y)| (x, y + 1))
                        .collect::<Vec<_>>();
                    list.extend(new_x_list.clone());
                    x_list = new_x_list;
                }
                part1 += width.min(height);
                square_fills.extend(list);
            }
        }
    }

    println!("Part 1: {}", part1);
}