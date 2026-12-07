use std::fmt;
use std::ops::{Add, Sub};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct Coord {
    pub x: isize,
    pub y: isize,
}

impl Coord {
    pub fn from_string(input: &str) -> Self {
        let Some((x, y)) = input.split_once(',') else {
            panic!("Input must contain a comma");
        };

        Coord {
            x: x.trim().parse().expect("x must be a valid integer"),
            y: y.trim().parse().expect("y must be a valid integer"),
        }
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Coord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Coord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

pub fn start_day(day: &str) {
    println!("Advent of Code 2026 - Day {:0>2}", day);
}

// Additional common functions

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        start_day("00");
    }
}
