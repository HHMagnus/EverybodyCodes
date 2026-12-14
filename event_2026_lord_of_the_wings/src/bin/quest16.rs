use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest16/input1.txt").unwrap();
    let chars = file.chars().collect::<Vec<char>>();
    let (part1, _) = flips(chars);
    println!("Part 1: {}", part1);

    let file = read_to_string("input/quest16/input2.txt").unwrap();
    let chars = file.chars().collect::<Vec<char>>();
    let chars = chars.repeat(10);
    let (_, part2) = flips(chars);
    println!("Part 2: {}", part2);

    let file = read_to_string("input/quest16/input3.txt").unwrap();
    let chars = file.chars()
        .map(|i| match i {
            'R' => 0u8,
            'G' => 1u8,
            'B' => 2u8,
            'Y' => 3u8,
            x => panic!("Invalid character: {}", x),
        }).collect::<Vec<u8>>();
    let chars = chars.repeat(100);
    println!("no probs");
    let (_, part2) = flips(chars);
    println!("Part 2: {}", part2);
}

fn flips<T>(mut chars: Vec<T>) -> (i32, usize)
    where T: PartialEq, T: Clone {
    let mut part1 = 0;
    let mut part2 = 0;
    let len = chars.len();
    let mut i = 0;
    while i < chars.len() {
        if i % 1000 == 0 {
            println!("{} / {} - {}", i, chars.len(), part1);

        }
        let curr = chars[i].clone();

        let mut j = chars.len() - 1;

        loop {
            while i + 1 < len && curr == chars[i + 1] {
                i += 1;
            }

            while chars[j] != curr {
                j -= 1;
            }

            if j == i {
                break;
            }

            let i = i + 1;
            part2 += j - i + 1;
            part1 += 1;
            chars[i..=j].reverse();
        }

        i += 1;
    }
    (part1, part2)
}