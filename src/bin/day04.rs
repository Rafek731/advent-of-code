use std::path::Path;

use advent_of_code::Solution;

pub struct Day04;

pub struct Instruction {
    pattern: Vec<u8>,
}

impl Instruction {
    pub fn new(data: &[u8]) -> Self {
        Self { pattern: data.to_vec() }
    }

    pub fn len(&self) -> usize {
        self.pattern.len()
    }

    pub fn matches(&mut self, code: &[u8]) -> bool {
        // the last chain may be incomplete then we go only to minimal length
        for chunk in code.chunks(self.len()) {
            for (p, &c) in self.pattern.iter_mut().zip(chunk) {
                if c == b'?' { continue; }
                if *p == b'?' { *p = c; }
                if *p != c { return false; }
            }
        }

        true
    }
}

impl Solution for Day04 {
    type Input = Vec<Vec<u8>>;
    type Answer1 = usize;
    type Answer2 = usize;

    fn parse(raw: &str) -> Self::Input {
        return raw.lines().map(|l: &str| l.as_bytes().to_vec()).collect();
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut cost = 0;

        for bar_code in input {
            for i in 0..bar_code.len() {
                let mut instruction = Instruction::new(&bar_code[0..=i]);

                if ! instruction.matches(&bar_code) {
                    continue;
                }

                cost += instruction.len();
                break;
            }
        }

        cost
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        let code: Vec<u8> = input.concat();
        let mut cost = 0;
        for i in 0..code.len() {
            let mut instruction = Instruction::new(&code[0..=i]);

            if ! instruction.matches(&code) {
                continue;
            }

            cost += instruction.len();
            break;
        }
        cost
    }
}

impl Day04 {

}

#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

    use crate::Day04;

    #[test]
    fn example_part1_1() {
        let input = Day04::parse("rgbrgbrgbr");
        assert_eq!(Day04::part1(&input), 3);
    }
    
    #[test]
    fn example_part1_2() {
        let input = Day04::parse("?rv");
        assert_eq!(Day04::part1(&input), 2);
    }
    
    #[test]
    fn example_part1_3() {
        let input = Day04::parse("o??v???y");
        assert_eq!(Day04::part1(&input), 5);
    }

    #[test]
    fn example_part1_4() {
        let input = Day04::parse("??bg?v??");
        assert_eq!(Day04::part1(&input), 4);
    }
    
    #[test]
    fn example_part1_5() {
        let input = Day04::parse("??b?????");
        assert_eq!(Day04::part1(&input), 1);
    }
    
    #[test]
    fn example_part1_6() {
        let input = Day04::parse("???");
        assert_eq!(Day04::part1(&input), 1);
    }

    #[test]
    fn example_part2() {
        let input = Day04::parse("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");
        assert_eq!(Day04::part2(&input), 16)
    }
}

pub fn main() {
    let input = Day04::load(Path::new("inputs/day04.txt"));
    println!("Part1: {}", Day04::part1(&input.clone()));
    println!("Part2: {}", Day04::part2(&input.clone()));
}

