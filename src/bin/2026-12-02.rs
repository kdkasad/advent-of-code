use std::io::{IsTerminal, Read};

use advent_of_code::Solution;

struct Problem;

fn input_to_offsets(input: &str) -> impl Iterator<Item = i32> {
    input.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        other => panic!("Invalid direction {other}"),
    })
}

impl<'a> Solution<'a> for Problem {
    type Output = i32;

    fn part1(input: &'a str) -> Self::Output {
        let mut pos = 0;
        for instruction in input_to_offsets(input) {
            // Distance traveled is (instruction - pos) mod 6.
            let distance = (instruction - pos).rem_euclid(6);
            pos += if distance == 0 { 6 } else { distance };
        }
        pos
    }

    fn part2(input: &'a str) -> Self::Output {
        let mut instruction_counts: [usize; 6] = [0; 6];
        let mut n_instructions = 0;
        for instruction in input_to_offsets(input) {
            instruction_counts[instruction as usize] += 1;
            n_instructions += 1;
        }
        let mut pos: i32 = 0;
        while n_instructions > 0 {
            // Farthest distance is instruction i such that
            // (i - cur_pos) mod 6 is maximized. Thus we try instruction
            // i = (cur_pos + k) mod 6 for k = 5, 4, 3, 2, 1
            for k in [6, 5, 4, 3, 2, 1] {
                let i = (pos + k).rem_euclid(6);
                if instruction_counts[i as usize] > 0 {
                    instruction_counts[i as usize] -= 1;
                    pos += k;
                    break;
                }
            }
            n_instructions -= 1;
        }
        pos
    }
}

fn main() {
    if std::io::stdin().is_terminal() {
        eprintln!("Waiting for input...");
    }

    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    let result = Problem::part1(&input);
    println!("Part 1: {}", result);
    let result = Problem::part2(&input);
    println!("Part 2: {}", result);
}

#[cfg(test)]
mod tests {
    #![allow(unused_imports)]

    use super::Problem;
    use advent_of_code::Solution as _;
    use pretty_assertions::assert_eq;

    #[test]
    fn part1_sample1() {}

    #[test]
    fn part2_sample1() {}
}
