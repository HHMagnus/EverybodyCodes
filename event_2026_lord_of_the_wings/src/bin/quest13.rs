use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest13/input1.txt").unwrap();
    let matrix = parse(&file);
    let part1 = solve(matrix);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest13/input2.txt").unwrap();
    let part2 = file.split("\n\n")
        .map(|file| parse(file))
        .map(|matrix| solve(matrix))
        .sum::<usize>();
    println!("Part 1: {}", part2);
}

#[derive(Debug, Copy, Clone)]
enum Direction {
    Clockwise,
    Counterclockwise,
}

#[derive(Debug)]
struct Clock {
    hands: usize,
    direction: Direction,
    current: usize,
    moves: usize,
}

fn parse(input: &str) -> Vec<Clock> {
    let lines = input.lines().collect::<Vec<_>>();
    let hands = lines[0].replace("hands ", "")
        .split(":")
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let direction = lines[1].replace("direction ", "")
        .split(":")
        .map(|x| match x {
            "CW" => Direction::Clockwise,
            "CCW" => Direction::Counterclockwise,
            _ => panic!("invalid direction {}", x),
        }).collect::<Vec<_>>();
    let current = lines[2].replace("current ", "")
        .split(":")
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let moves = lines[3].replace("move ", "")
        .split(":")
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();

    (0..hands.len()).into_iter()
        .map(|i| Clock {
            hands: hands[i],
            direction: direction[i],
            current: current[i],
            moves: moves[i],
        }).collect()
}

#[derive(Debug)]
enum Move {
    Static(f64),
    Clock(f64, f64),
    Counter(f64, f64),
}

impl Clock {
    fn rotate(self: &mut Self) -> Move {
        let before = self.fraction();
        if self.moves == 0 {
            return Move::Static(before);
        }
        self.moves -= 1;
        match self.direction {
            Direction::Clockwise => {
                self.current += 1;
                self.current %= self.hands;
            },
            Direction::Counterclockwise => {
                if self.current == 0 {
                    self.current = self.hands - 1;
                } else {
                    self.current -= 1;
                }
            }
        }
        let after = self.fraction();
        match self.direction {
            Direction::Clockwise => Move::Clock(before, after),
            Direction::Counterclockwise => Move::Counter(before, after),
        }
    }

    fn fraction(self: &Self) -> f64 {
        self.current as f64 / self.hands as f64
    }
}

impl Move {
    fn passes_by(self: &Self, other: &Self) -> bool {
        match (self, other) {
            (Move::Static(_), Move::Static(_)) => false,
            (Move::Static(_), Move::Clock(_, _)) => other.passes_by(self),
            (Move::Static(_), Move::Counter(_, _)) => other.passes_by(self),
            (Move::Clock(b1, a1), Move::Static(b2)) => {
                if *a1 == 0.0 {
                    *b2 == 0.0 || b1 < b2
                } else {
                    b1 < b2 && b2 <= a1
                }
            },
            (Move::Counter(b1, a1), Move::Static(b2)) => {
                if *b1 == 0.0 {
                    a1 <= b2
                } else {
                    a1 <= b2 && b2 < b1
                }
            },
            (Move::Clock(b1, a1), Move::Clock(b2, a2)) => {
                if b1 == b2 {
                    return false;
                }
                if a1 == a2 {
                    return true;
                }
                if *a1 == 0.0 {
                    return b1 < b2;
                }
                if *a2 == 0.0 {
                    return b2 < b1;
                }
                b1 < b2 && b2 < a1 && b1 < a2 && a2 < a1
                    || b2 < b1 && b1 < a2 && b2 < a1 && a1 < a2
            }
            (Move::Counter(_, _), Move::Clock(_, _)) => other.passes_by(self),
            (Move::Clock(b1, a1), Move::Counter(b2, a2)) => {
                if b1 == b2 {
                    return false;
                }
                if a1 == a2 {
                    return true;
                }

                (*b2 == 0.0 || b1 < b2) && (*a1 == 0.0 || a2 <= a1)
            },
            (Move::Counter(b1, a1), Move::Counter(b2, a2)) => {
                if b1 == b2 {
                    return false;
                }
                if a1 == a2 {
                    return true;
                }

                let first_higher = *b1 == 0.0 || (*b2 != 0.0 && b1 > b2);
                if first_higher { a1 < a2 } else { a2 < a1 }
            },
        }
    }
}

fn solve(mut clocks: Vec<Clock>) -> usize {
    let max = clocks.iter().map(|c| c.moves).max().unwrap();
    let mut count = 0;
    for _ in 0..max {
        let mut rotations = Vec::new();

        for clock in &mut clocks {
            let rotate = clock.rotate();
            rotations.push(rotate);
        }

        for i in 0..rotations.len() {
            for j in i+1..rotations.len() {
                let rotation1 = &rotations[i];
                let rotation2 = &rotations[j];

                if rotation1.passes_by(rotation2) {
                    count += 1;
                }
            }
        }
    }

    count
}

