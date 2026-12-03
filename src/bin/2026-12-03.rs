use std::{
    cmp::min,
    io::{IsTerminal, Read},
};

use advent_of_code::Solution;

fn load_grid(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().map(|c| c == '#').collect())
        .collect()
}

fn get(grid: &[Vec<bool>], y: i32, x: i32) -> bool {
    if y < 0 || x < 0 || y >= grid.len() as i32 || x >= grid[y as usize].len() as i32 {
        false
    } else {
        grid[y as usize][x as usize]
    }
}

struct Problem;
impl<'a> Solution<'a> for Problem {
    type Output = i32;

    fn part1(input: &'a str) -> Self::Output {
        let grid = load_grid(input);
        let h = grid.len();
        let w = grid[0].len();

        let mut n_squares = 0;
        for y in 0..(h - 1) {
            for x in 0..(w - 1) {
                if !grid[y][x] {
                    continue;
                }
                for l in 1..min(h - y, w - x) {
                    if grid[y + l][x] && grid[y][x + l] && grid[y + l][x + l] {
                        n_squares += 1;
                    }
                }
            }
        }
        n_squares
    }

    fn part2(input: &'a str) -> Self::Output {
        let grid = load_grid(input);
        let h = grid.len() as i32;
        let w = grid[0].len() as i32;

        let mut n_squares = 0;
        for y in 0..(h - 1) {
            for x in 0..(w - 1) {
                if !grid[y as usize][x as usize] {
                    continue;
                }
                for dx in 1..w {
                    for dy in 0..h {
                        if dy == 0 && dx == 0 {
                            continue;
                        }
                        let topright = get(&grid, y + dy, x + dx);
                        let bottomright = get(&grid, y + dy + dx, x + dx - dy);
                        let bottomleft = get(&grid, y + dx, x - dy);
                        if topright && bottomright && bottomleft {
                            n_squares += 1;
                        }
                    }
                }
            }
        }
        n_squares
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
