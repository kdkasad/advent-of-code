use std::{
    collections::HashMap,
    hash::Hash,
    io::{IsTerminal, Read},
};

use advent_of_code::Solution;

struct Problem;

/// Computes a histogram of the input iterator's values and returns the
/// histogram as a series of `(value, count)` pairs sorted by count in ascending
/// order.
fn compute_sorted_histogram<T: Eq + Hash>(input: impl IntoIterator<Item = T>) -> Vec<(T, usize)> {
    let mut histogram = HashMap::new();
    for x in input {
        *histogram.entry(x).or_insert(0) += 1;
    }
    let mut pairs: Vec<(T, usize)> = histogram.into_iter().collect();
    pairs.sort_unstable_by_key(|(_key, count)| *count);
    pairs
}

impl<'a> Solution<'a> for Problem {
    type Output = u32;

    fn part1(input: &'a str) -> Self::Output {
        let buckets =
            compute_sorted_histogram(input.lines().map(|line| line.parse::<u32>().unwrap()));
        let n = buckets.len();
        buckets[n - 1].0 * buckets[n - 2].0 * buckets[n - 3].0
    }

    fn part2(input: &'a str) -> Self::Output {
        let buckets =
            compute_sorted_histogram(input.lines().map(|line| line.parse::<u32>().unwrap()));
        buckets[0].0 * buckets[1].0 * buckets[2].0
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
