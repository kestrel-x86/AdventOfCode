use crate::Base;
use std::{collections::HashSet, fmt::Display};

#[derive(PartialEq, Eq, Hash, Clone)]
struct P {
    x: usize,
    y: usize,
}

pub struct Day03 {
    trees: Vec<P>,
    map_size: P,
}

impl Day03 {
    pub fn new() -> Day03 {
        return Day03 {
            trees: Vec::new(),
            map_size: P { x: 0, y: 0 },
        };
    }
}

impl Base for Day03 {
    fn parse_input(&mut self, raw_input: String) {
        for (y, line) in raw_input.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    self.trees.push(P { x, y });
                }
            }
        }
        self.map_size = P {
            x: raw_input.lines().next().unwrap().len(),
            y: raw_input.lines().count(),
        };
    }

    fn part1(&mut self) -> Box<dyn Display> {
        let mut count = 0;
        let trees = HashSet::<P>::from_iter(self.trees.iter().cloned());
        for tl in &trees {
            let mut br = P {
                x: tl.x + 1,
                y: tl.y + 1,
            };
            while br.x < self.map_size.x && br.y < self.map_size.y {
                if trees.contains(&br) {
                    let tr = P { x: br.x, y: tl.y };
                    let bl = P { x: tl.x, y: br.y };
                    if trees.contains(&tr) && trees.contains(&bl) {
                        count += 1;
                    }
                }
                br.x += 1;
                br.y += 1;
            }
        }
        return Box::new(count);
    }

    fn part2(&mut self) -> Box<dyn Display> {
        let mut count = 0;

        for top_i in 0..self.trees.len() {
            for right_i in (top_i + 1)..self.trees.len() {
                let dist_tr = manhattan(&self.trees[top_i], &self.trees[right_i]);

                for left_i in (right_i + 1)..self.trees.len() {
                    let dist_tl = manhattan(&self.trees[top_i], &self.trees[left_i]);

                    if dist_tl != dist_tr {
                        continue;
                    }

                    for bottom_i in (left_i + 1)..self.trees.len() {
                        let dist_bl = manhattan(&self.trees[bottom_i], &self.trees[left_i]);
                        let dist_br = manhattan(&self.trees[bottom_i], &self.trees[right_i]);

                        if dist_bl != dist_tr || dist_br != dist_tl {
                            continue;
                        }

                        // check that diagonals match
                        if manhattan(&self.trees[top_i], &self.trees[bottom_i])
                            != manhattan(&self.trees[right_i], &self.trees[left_i])
                        {
                            continue;
                        }
                        count += 1;
                    }
                }
            }
        }

        return Box::new(count);
    }
}

fn manhattan(a: &P, b: &P) -> usize {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}
