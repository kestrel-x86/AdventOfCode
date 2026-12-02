use crate::Base;
use std::fmt::Display;

pub struct Day01 {
    input: Vec<usize>,
}

impl Day01 {
    pub fn new() -> Day01 {
        return Day01 { input: Vec::new() };
    }
}

impl Base for Day01 {
    fn parse_input(&mut self, raw_input: String) {
        self.input = raw_input.lines().map(|l| l.parse().unwrap()).collect();
    }

    fn part1(&mut self) -> Box<dyn Display> {
        let mut ids = self.input.clone();
        ids.sort();

        return Box::new(find(&ids, true));
    }

    fn part2(&mut self) -> Box<dyn Display> {
        let mut ids = self.input.clone();
        ids.sort();

        return Box::new(find(&ids, false));
    }
}

fn find(ids: &Vec<usize>, most: bool) -> usize {
    let mut counts = Vec::with_capacity(ids.len());
    let mut c = (ids[0], 1);
    for id in &ids[1..] {
        if *id == c.0 {
            c.1 += 1;
        } else {
            counts.push(c);
            c = (*id, 1);
        }
    }

    if most {
        counts.sort_by(|a, b| b.1.cmp(&a.1));
    } else {
        counts.sort_by(|a, b| a.1.cmp(&b.1));
    };

    let mut ans = 1;
    for (id, _count) in &counts[0..=2] {
        ans *= id;
    }
    return ans;
}
