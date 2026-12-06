use crate::Base;
use std::{collections::HashSet, fmt::Display};

pub struct Day05 {
    buttons: Vec<Box<dyn Fn(usize) -> usize>>,
}

impl Day05 {
    pub fn new() -> Day05 {
        return Day05 {
            buttons: Vec::new(),
        };
    }
}

impl Base for Day05 {
    fn parse_input(&mut self, raw_input: String) {
        for btn in raw_input.split(' ').map(|x| x.as_bytes()) {
            if btn.len() == 3 {
                // [N]
                let n = (btn[1] - 48) as usize;
                self.buttons.push(Box::new(move |v| v * 10 + n));
            } else if btn[1] == '*' as u8 {
                // [*N]
                let n = (btn[2] - 48) as usize;
                self.buttons.push(Box::new(move |v| v * n));
            } else if btn[1] == '/' as u8 {
                // [/N]
                let n = (btn[2] - 48) as usize;
                self.buttons.push(Box::new(move |v| v / n));
            } else if btn[2] == '-' as u8 {
                // [N->M]
                let n = btn[1] as char;
                let m = (btn[4] as char).to_string();
                self.buttons.push(Box::new(move |v| {
                    v.to_string().replace(n, &m).parse().unwrap()
                }));
            } else if btn[1] == 'o' as u8 {
                // [oct]
                self.buttons.push(Box::new(move |v| to_oct(v)));
            } else {
                // [bksp]
                self.buttons.push(Box::new(move |v| v / 10));
            }
        }
    }

    fn part1(&mut self) -> Box<dyn Display> {
        const PRESSES: usize = 3;
        let mut nums = HashSet::new();
        for combo in iter_indexes::<PRESSES>(self.buttons.len() as u32) {
            let mut screen = 0;
            for btn_i in combo {
                screen = self.buttons[btn_i as usize](screen);
            }
            nums.insert(screen);
        }

        return Box::new(nums.iter().sum::<usize>());
    }

    fn part2(&mut self) -> Box<dyn Display> {
        let mut stack = Vec::new();
        let mut seen = HashSet::new();

        stack.push(0);

        while let Some(screen) = stack.pop() {
            for button in &self.buttons {
                let next = button(screen);
                if next == screen || next > 9999 || seen.contains(&next) {
                    continue;
                }
                seen.insert(next);
                stack.push(next);
            }
        }
        return Box::new(seen.iter().sum::<usize>());
    }
}

fn to_oct(mut n: usize) -> usize {
    let mut r = 0;
    let mut p = 1;
    while n >= 8 {
        r += (n % 8) * p;
        p *= 10;
        n /= 8;
    }
    r += n * p;
    r
}

/// Returns an iterator that produces [u32; W] where the array is increased like an odometer,
/// the least sig (last) digit is incrememented to `base` before carrying over to the next
pub fn iter_indexes<const W: usize>(base: u32) -> impl Iterator<Item = [u32; W]> {
    let mut digits = [0; W];
    let mut fin = false;

    return std::iter::from_fn(move || {
        let o = digits.clone();

        let mut i = W;
        if fin {
            return None;
        }
        loop {
            if i == 0 {
                fin = true;
                break;
            }
            i -= 1;
            digits[i] += 1;
            if digits[i] < base {
                break;
            }
            digits[i] = 0;
        }
        return Some(o);
    });
}
