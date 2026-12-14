use std::fs::read_to_string;

fn main() {
    let file = read_to_string("input/quest16/input1.txt").unwrap();
    let mut chars = file.chars().collect::<Vec<char>>();

    let mut part1 = 0;
    let len = chars.len();
    let mut i = 0;
    while i < chars.len() {
        let curr = chars[i];

        while i+1 < len && curr == chars[i+1] {
            i += 1;
        }

        let mut j = i;
        while j < len && chars[j] == curr {
            j += 1;
        }
        while j < len && chars[j] != curr {
            j += 1;
        }

        if j != len {
            let mut j = len-1;
            while chars[j] != curr {
                j -= 1;
            }
            let mut i = i + 1;
            while i < j {
                let temp = chars[i];
                chars[i] = chars[j];
                chars[j] = temp;
                i += 1;
                j -= 1;
            }
            part1 += 1;
            continue
        }

        i += 1;
    }

    println!("Part 1: {}", part1);
}