use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest14/input1.txt").unwrap();
    let matrix = file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut part1 = matrix.len() * 2 + matrix[0].len() * 2;

    println!("{}", part1);

    for y in 0..matrix.len() {
        for x in 0..matrix[0].len() {
            if y < matrix.len()-1 && matrix[y][x] != matrix[y+1][x] {
                part1 += 1;
            }
            if x < matrix[y].len()-1 && matrix[y][x] != matrix[y][x+1] {
                part1 += 1;
            }
        }
    }

    println!("Part 1: {}", part1);
}