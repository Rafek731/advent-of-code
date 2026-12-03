use std::path::Path;

use advent_of_code::Solution;
use itertools::Itertools;

pub struct Day02;

impl Solution for Day02 {
    type Input = String;
    type Answer1 = usize;
    type Answer2 = usize;

    fn parse(raw: &str) -> Self::Input {
        return raw.to_string();
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut current: char = 'r';
        let mut dist = 0;
        
        for c in input.chars() {
            dist += Day02::DISTANCES[Day02::value(current)][Day02::value(c)];
            current = c;
        }
        
        dist
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        let mut counts: Vec<(char, usize)> = input
            .chars()
            .counts()
            .into_iter()
            .sorted_by_key(|&(c,_)| Day02::value(c))
            .collect();

        let mut current_color = 'r';

        let mut distance: usize =  if counts[0].0 == 'r' {
            6 * counts.remove(0).1
        } else  {
            0
        };

        while ! counts.is_empty() {
            let pair = counts.pop().unwrap();
            distance += Day02::DISTANCES[Day02::value(current_color)][Day02::value(pair.0)];
            distance += 6 * (pair.1 - 1);
            current_color = pair.0;
        }

        distance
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

    pub const DISTANCES: [[usize; 6]; 6] = [
        [6, 1, 2, 3, 4, 5], // r
        [5, 6, 1, 2, 3, 4], // o
        [4, 5, 6, 1, 2, 3], // y
        [3, 4, 5, 6, 1, 2], // g
        [2, 3, 4, 5, 6, 1], // b
        [1, 2, 3, 4, 5, 6], // v
    ];
    pub const STATES: [char; 6] = ['r','o','y','g','b','v'];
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
    fn example_part2_1() {
        let input = Day02::parse("rybryb");
        assert_eq!(Day02::part2(&input), 32)
    }

    #[test]
    fn example_part2_2() {
        let input = Day02::parse("vrvbvg");
        assert_eq!(Day02::part2(&input), 33)
    }
    
    #[test]
    fn example_part2_3() {
        let input = Day02::parse("groovyyoyo");
        assert_eq!(Day02::part2(&input), 55)
    }

    #[test]
    fn example_part2_4() {
        let input = Day02::parse("roygbvroygbvroygbv");
        assert_eq!(Day02::part2(&input), 103)
    }
}

pub fn main() {
    let input = Day02::load(Path::new("inputs/day02.txt"));
    println!("Part1: {}", Day02::part1(&input.clone()));
    println!("Part2: {}", Day02::part2(&input.clone()));
}

