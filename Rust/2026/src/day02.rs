use crate::Base;
use std::fmt::Display;

pub struct Day02 {
    input: String,
}

const fn position(c: char) -> isize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

impl Day02 {
    pub fn new() -> Day02 {
        return Day02 {
            input: String::new(),
        };
    }
}

impl Base for Day02 {
    fn parse_input(&mut self, raw_input: String) {
        self.input = raw_input;
    }

    fn part1(&mut self) -> Box<dyn Display> {
        let mut distance = 0;
        let mut current = 0;
        for c in self.input.chars() {
            let next = position(c);
            let mut dist = next - current;
            if dist < 1 {
                dist += 6
            };
            distance += dist;
            current = next;
        }
        return Box::new(distance);
    }

    fn part2(&mut self) -> Box<dyn Display> {
        let mut distance = 1isize;
        for c in "rvbgyo".chars() {
            let n = self.input.chars().filter(|x| *x == c).count() as isize;
            distance += (n * 6) - 1;
        }
        return Box::new(distance);
    }
}
