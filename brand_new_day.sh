#!/usr/bin/env bash

set -Ceuo pipefail

if [[ "advent-of-code" != "$(basename $(pwd))" ]]; then
    echo "Only run this script from repo root" >&2
    exit 1
fi

if [[ $# != 1 ]] || [[ "$1" =~ '\d\d' ]]; then
    echo "Pass 2 digit number (0-padded)" >&2
    exit 2
fi


num=$1
dir="src/bin"
filename="day$num.rs"

mkdir -p "$dir"

echo "\
use std::path::Path;

use advent_of_code::Solution;

pub struct Day$num;

impl Solution for Day$num {
    type Input = ...;
    type Answer1 = ...;
    type Answer2 = ...;

    fn parse(raw: &str) -> Self::Input {
        todo!();
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        todo!();
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        todo!();
    }
}

impl Day$num {
    // helpers
}

#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

    use crate::Day$num;

    const EXAMPLE: &str = \"\";

    #[test]
    fn example_part1() {
        let input = Day$num::parse(EXAMPLE);
        assert_eq!(Day$num::part1(&input), ...);
    }

    #[test]
    fn example_part2() {
        let input = Day$num::parse(EXAMPLE);
        assert_eq!(Day$num::part2(&input), ...)
    }
}

pub fn main() {
    let input = Day$num::load(Path::new(\"inputs/day$num.txt\"));
    println!(\"Part1: {}\", Day$num::part1(&input.clone()));
    println!(\"Part2: {}\", Day$num::part2(&input.clone()));
}
" > "$dir/$filename"

echo "Successfully written to $dir/$filename"
