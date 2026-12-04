use std::io::{IsTerminal, Read};

use advent_of_code::Solution;

fn stride(barcode: &str, offset: usize, stride: usize) -> impl Iterator<Item = char> {
    barcode.chars().skip(offset).step_by(stride)
}

fn all_compatible(it: impl Iterator<Item = char>) -> bool {
    let mut colors = it.filter(|&c| c != '?');
    match colors.next() {
        Some(c) => colors.all(|c2| c == c2),
        None => true,
    }
}

struct Problem;
impl<'a> Solution<'a> for Problem {
    type Output = usize;

    fn part1(input: &'a str) -> Self::Output {
        let mut count = 0;
        for line in input.trim().lines() {
            let barcode = line.trim();
            let min = (1..=barcode.len())
                .find(|&candidate_len| {
                    (0..candidate_len)
                        .all(|offset| all_compatible(stride(barcode, offset, candidate_len)))
                })
                .unwrap();
            count += min;
        }
        count
    }

    fn part2(input: &'a str) -> Self::Output {
        let mut s = String::new();
        for line in input.trim().lines() {
            s.push_str(line.trim());
        }
        Self::part1(&s)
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
