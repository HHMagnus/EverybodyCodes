use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest19/input1.txt").unwrap();
    let grids = file.split("\n\n")
        .map(|grid| grid.lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let grid1 = &grids[0];
    let grid2 = &grids[1];

    let mut counts: HashMap<_, usize> = HashMap::new();

    for y in 0..grid1.len() {
        for x in 0..grid1[y].len() {
            let color1 = grid1[y][x];
            let color2 = grid2[y][x];

            let mixed = mix(color1, color2);

            *counts.entry(mixed).or_default() += 1;
        }
    }

    let mut counts = counts.into_values().collect::<Vec<_>>();
    counts.sort();
    counts.reverse();

    let part1 = counts[0] * counts[1] * counts[2];

    println!("Part 1: {}", part1);

}

fn mix(mut a: char, mut b: char) -> char {
    if a == 'K' || b == 'K' {
        return 'K';
    }
    if a == b {
        return a;
    }
    if a > b {
        let c = a;
        a = b;
        b = c;
    }
    if a == 'C' && b == 'M' {
        return 'B';
    }
    if a == 'C' && b == 'Y' {
        return 'G';
    }
    if a == 'M' && b == 'Y' {
        return 'R';
    }
    panic!("Could not mix {} {}", a, b);
}