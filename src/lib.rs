use std::{fmt::Display, fs, path::Path};


pub trait Solution {
    type Input;
    type Answer1: Display;
    type Answer2: Display;

    fn part1(input: &Self::Input) -> Self::Answer1;
    fn part2(input: &Self::Input) -> Self::Answer2;
    fn parse(raw: &str) -> Self::Input;
    fn load(path: &Path) -> Self::Input {
        let content: String = fs::read_to_string(path).unwrap();
        Self::parse(&content)
    }
}
