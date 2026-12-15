use std::collections::{BTreeSet, VecDeque};
use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest17/input1.txt").unwrap();
    let matrix = parse(file);
    let part1 = part1(matrix);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest17/input2.txt").unwrap();
    let matrix = parse(file);
    let part2 = edge_len((0, 0), &matrix, &mut BTreeSet::new());
    println!("Part 2: {}", part2);

    let file = read_to_string("input/quest17/input3.txt").unwrap();
    let matrix = parse(file);
    let edges = edge_len((0, 0), &matrix, &mut BTreeSet::new());
    let half = edge_rider((0, 0), 0, Dir::Down, Wall::Left, &matrix);
    let part3 = half.min(edges - half);
    println!("Part 3: {}", part3);
}

fn parse(file: String) -> Vec<Vec<char>> {
    file.lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

#[derive(Debug, Copy, Clone)]
enum Dir {
    Down,
    Right,
    Left,
    Up
}

#[derive(Debug, Copy, Clone)]
#[derive(PartialEq)]
enum Wall {
    Top,
    Bottom,
    Right,
    Left,
}

fn edge_rider((x, y): (usize, usize), len: i32, dir: Dir, wall: Wall, matrix: &Vec<Vec<char>>) -> i32 {
    let max_y = matrix.len() - 1;
    let max_x = matrix[y].len() - 1;

    if x == max_x && y == max_y && Wall::Bottom == wall {
        return match dir {
            Dir::Up => panic!("Some logic is wrong 1"),
            Dir::Left => panic!("Some logic is wrong 2"),
            Dir::Down => len + 2,
            Dir::Right => len + 1,
        };
    }

    let down = y < max_y && matrix[y + 1][x] != '.';
    let up = y > 0 && matrix[y - 1][x] != '.';
    let right = x < max_x && matrix[y][x + 1] != '.';
    let left = x > 0 && matrix[y][x - 1] != '.';

    match dir {
        Dir::Down => {
            if Wall::Right == wall && right {
                edge_rider((x + 1, y), len, Dir::Right, Wall::Top, matrix)
            } else if Wall::Left == wall && left {
                edge_rider((x - 1, y), len, Dir::Left, Wall::Top, matrix)
            } else if down {
                edge_rider((x, y + 1), len + 1, dir, wall, matrix)
            } else {
                edge_rider((x, y), len + 1, match wall {
                    Wall::Right => Dir::Left,
                    Wall::Left => Dir::Right,
                    x => panic!("Unknown wall: {:?}", x)
                }, Wall::Bottom, matrix)
            }
        }
        Dir::Right => {
            if Wall::Bottom == wall && down {
                edge_rider((x, y + 1), len, Dir::Down, Wall::Left, matrix)
            } else if Wall::Top == wall && up {
                edge_rider((x, y - 1), len, Dir::Up, Wall::Left, matrix)
            } else if right {
                edge_rider((x + 1, y), len + 1, dir, wall, matrix)
            } else {
                edge_rider((x, y), len + 1, match wall {
                    Wall::Top => Dir::Down,
                    Wall::Bottom => Dir::Up,
                    x => panic!("Unknown wall: {:?}", x)
                }, Wall::Right, matrix)
            }
        }
        Dir::Left => {
            if Wall::Bottom == wall && down {
                edge_rider((x, y + 1), len, Dir::Down, Wall::Right, matrix)
            } else if Wall::Top == wall && up {
                edge_rider((x, y - 1), len, Dir::Up, Wall::Right, matrix)
            } else if left {
                edge_rider((x - 1, y), len + 1, dir, wall, matrix)
            } else {
                edge_rider((x, y), len + 1, match wall {
                    Wall::Top => Dir::Down,
                    Wall::Bottom => Dir::Up,
                    x => panic!("Unknown wall: {:?}", x)
                }, Wall::Left, matrix)
            }
        }
        Dir::Up => {
            if Wall::Right == wall && right {
                edge_rider((x + 1, y), len, Dir::Right, Wall::Bottom, matrix)
            } else if Wall::Left == wall && down {
                edge_rider((x - 1, y), len, Dir::Left, Wall::Bottom, matrix)
            } else if up {
                edge_rider((x, y - 1), len + 1, dir, wall, matrix)
            } else {
                edge_rider((x, y), len + 1, match wall {
                    Wall::Right => Dir::Left,
                    Wall::Left => Dir::Right,
                    x => panic!("Unknown wall: {:?}", x)
                }, Wall::Top, matrix)
            }
        }
    }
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