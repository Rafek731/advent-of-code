use std::path::Path;

use advent_of_code::Solution;

pub struct Day03;

impl Solution for Day03 {
    type Input = Vec<Vec<bool>>;
    type Answer1 = i64;
    type Answer2 = i64;

    fn parse(raw: &str) -> Self::Input {
        raw.lines()
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut count: i64 = 0;
        let (n, m) = (input.len(), input[0].len());

        for i in 0..n-1 {
            for j in 0..m-1 {
                if ! input[i][j] {
                    continue;
                }

                for k in j+1..m {
                    let side = k-j;
                    if i+side >= n {
                        break;
                    }
                    if input[i][k] && input[i+side][j] && input[i+side][k] {
                        count += 1;
                    }
                }

            }
        }

        count
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        todo!();
    }
}

impl Day03 {

}

#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

    use crate::Day03;

    #[test]
    fn example_part1_1() {
        for grid in GRIDS1 {
            let input = Day03::parse(grid);
            assert_eq!(Day03::part1(&input), 1);
        }
    }

    #[test]
    fn example_part1_2() {
        for grid in GRIDS2 {
            let input = Day03::parse(grid);
            assert_eq!(Day03::part1(&input), 2);
        }
    }

        #[test]
    fn example_part1_3() {
        let input = Day03::parse(GRID5);
        assert_eq!(Day03::part1(&input), 5);
    }

    #[test]
    fn example_part1_4() {
        let input = Day03::parse(GRID30);
        assert_eq!(Day03::part1(&input), 30);
    }

    #[test]
    fn example_part2() {
        let input = Day03::parse("");
        assert_eq!(Day03::part2(&input), 0)
    }
        const GRIDS1: [&str; 4] = [
"\
.#..#
.....
.....
.#..#
.....",

"\
.#..#
.....
.....
.#..#
.....",

"\
.....
.....
.##..
.##..
.....",

"\
#.###
.##.#
##.##
.#.#.
.##.#"
    ];

    const GRIDS2: [&str; 4] =[
"\
#..#
.##.
.##.
#..#",

"\
#...#
.....
..#.#
.....
#.#.#",

"\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",

"\
.##..
.##.#
.....
#.##.
..##."
    ];

    const GRID5: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const GRID30: &str = "\
#####
#####
#####
#####
#####";

}

pub fn main() {
    let input = Day03::load(Path::new("inputs/day03.txt"));
    println!("Part1: {}", Day03::part1(&input.clone()));
    println!("Part2: {}", Day03::part2(&input.clone()));
}

