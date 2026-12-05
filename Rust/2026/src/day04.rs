use crate::Base;
use std::fmt::Display;

pub struct Day04 {
    input: String,
}

const WILDCARD: u8 = '?' as u8;

impl Day04 {
    pub fn new() -> Day04 {
        return Day04 {
            input: String::new(),
        };
    }
}

impl Base for Day04 {
    fn parse_input(&mut self, raw_input: String) {
        self.input = raw_input;
    }

    fn part1(&mut self) -> Box<dyn Display> {
        let mut count = 0;
        for line in self.input.lines() {
            count += line_cost(line);
        }
        return Box::new(count);
    }

    fn part2(&mut self) -> Box<dyn Display> {
        let line = self.input.replace('\n', "");
        return Box::new(line_cost(&line));
    }
}

fn line_cost(line: &str) -> usize {
    let mut line_cost = 0;
    let bts = line.as_bytes();
    for window_size in 1..line.len() {
        let mut ok = true;
        for ind in 0..=window_size {
            let samples = bts
                .iter()
                .skip(ind)
                .step_by(window_size)
                .filter(|x| **x != WILDCARD)
                .collect::<Vec<&u8>>();

            let u = count_unique(&samples);
            if u > 1 {
                ok = false;
                break;
            }
        }
        if ok {
            line_cost = window_size;
            break;
        }
    }
    if line_cost == 0 {
        line_cost = bts.len();
    }
    line_cost
}

fn count_unique<T>(v: &Vec<T>) -> usize
where
    T: Eq,
    T: PartialEq,
{
    let n = v.len();
    if n == 0 {
        return 0;
    }

    let mut count = 1;
    for i in 1..n {
        let mut j = 0;
        while j < i {
            if v[i] == v[j] {
                break;
            }
            j += 1;
        }
        if i == j {
            count += 1;
        }
    }
    count
}
