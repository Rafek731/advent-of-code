use std::path::Path;

use itertools::Itertools;

use advent_of_code::Solution;

pub struct Day01;

impl Solution for Day01 {
    type Input = Vec<i64>;
    type Answer1 = i64;
    type Answer2 = i64;

    fn parse(raw: &str) -> Self::Input {
        raw.lines()
            .map(|s| {s.parse::<i64>().unwrap()})
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut counts: Vec<(i64, usize)> = input.iter().copied().counts().into_iter().collect();
        let last_idx = counts.len() - 1;
        Self::select(3, &mut counts, 0, last_idx, true);
        counts[0].0 * counts[1].0 * counts[2].0
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        let mut counts: Vec<(i64, usize)> = input.iter().copied().counts().into_iter().collect();
        let last_idx = counts.len() - 1;
        Self::select(3, &mut counts, 0, last_idx, false);
        counts[0].0 * counts[1].0 * counts[2].0
    }
}

impl Day01 {
    fn partition(list: &mut Vec<(i64, usize)>, left: usize, right: usize, pivot_idx: usize, most_frequent: bool) -> usize {
        let pivot: usize = list[pivot_idx].1;
        let mut store_idx: usize = left;
        
        list.swap(pivot_idx, right);

        for i in left..right {
            if most_frequent && list[i].1 >= pivot{
                list.swap(store_idx, i);
                store_idx += 1
            } else if ! most_frequent && list[i].1 <= pivot {
                list.swap(store_idx, i);
                store_idx += 1
            }
        }
        list.swap(store_idx, right);
        store_idx
    }

    fn select(k: usize, list: &mut Vec<(i64, usize)>, left: usize, right: usize, most_frequent: bool) -> usize {
        if left == right {
            return left;
        }
        let mut pivot_idx = right;
        pivot_idx = Self::partition(list, left, right, pivot_idx, most_frequent);
        
        if k == pivot_idx {
            return k;
        } else if k < pivot_idx {
            return Self::select(k, list, left, pivot_idx - 1, most_frequent);
        } else {
            return Self::select(k, list, pivot_idx + 1, right, most_frequent);
        }
    }
}

#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

use crate::Day01;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn example_part1() {
        let input = Day01::parse(EXAMPLE);
        assert_eq!(Day01::part1(&input), 186276);
    }

    #[test]
    fn example_part2() {
        let input = Day01::parse(EXAMPLE);
        assert_eq!(Day01::part2(&input), 193050)
    }
}

pub fn main() {
    let input = Day01::load(Path::new("inputs/day01.txt"));
    println!("Part1: {}", Day01::part1(&input.clone()));
    println!("Part2: {}", Day01::part2(&input.clone()));
}
