use std::path::Path;

use advent_of_code::Solution;
use itertools::Itertools;

pub struct Day02;

impl Solution for Day02 {
    type Input = String;
    type Answer1 = i64;
    type Answer2 = i64;

    fn parse(raw: &str) -> Self::Input {
        return raw.to_string();
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut current: char = 'r';
        let mut dist: i64 = 0;
        
        for c in input.chars() {
            dist += Day02::DISTANCES[Day02::value(current)][Day02::value(c)];
            current = c;
        }
        
        dist
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        let counts = input.chars().counts().iter().collect();
    }
}

impl Day02 {
    pub fn value(c: char) -> usize {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!()
        }
    }

    pub const DISTANCES: [[i64; 6]; 6] = [
        [6, 1, 2, 3, 4, 5], // r
        [5, 6, 1, 2, 3, 4], // o
        [4, 5, 6, 1, 2, 3], // y
        [3, 4, 5, 6, 1, 2], // g
        [2, 3, 4, 5, 6, 1], // b
        [1, 2, 3, 4, 5, 6], // v
    ];
}



#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

    use crate::Day02;

    #[test]
    fn example_part1_1() {
        let input = Day02::parse("roygbv");
        assert_eq!(Day02::part1(&input), 11);
    }
    #[test]
    fn example_part1_2() {
        let input = Day02::parse("vbgyor");
        assert_eq!(Day02::part1(&input), 30);
    }
    #[test]
    fn example_part1_3() {
        let input = Day02::parse("vvvvvv");
        assert_eq!(Day02::part1(&input), 35);
    }

    #[test]
    fn example_part2() {
        let input = Day02::parse("");
        assert_eq!(Day02::part2(&input), 0)
    }
}

pub fn main() {
    let input = Day02::load(Path::new("inputs/day02.txt"));
    println!("Part1: {}", Day02::part1(&input.clone()));
    println!("Part2: {}", Day02::part2(&input.clone()));
}

