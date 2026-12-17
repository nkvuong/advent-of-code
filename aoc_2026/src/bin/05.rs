use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "05";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

enum ACTION {
    MUL,
    DIV,
    APP,
    OCT,
    BKSP,
    REP,
}

struct Instruction {
    action: ACTION,
    prev: usize,
    cur: usize,
}

fn main() -> Result<()> {
    start_day(DAY);

    fn parse_ins(input: &str) -> Instruction {
        match input {
            s if let Some(rest) = s.strip_prefix('*') => {
                return Instruction {
                    action: ACTION::MUL,
                    prev: 0,
                    cur: rest.parse().unwrap(),
                };
            }
            s if let Some(rest) = s.strip_prefix('/') => {
                return Instruction {
                    action: ACTION::DIV,
                    prev: 0,
                    cur: rest.parse().unwrap(),
                };
            }
            s if let Some((left, right)) = s.split_once("->") => {
                return Instruction {
                    action: ACTION::REP,
                    prev: left.parse().unwrap(),
                    cur: right.parse().unwrap(),
                };
            }
            s if s.contains("oct") => {
                return Instruction {
                    action: ACTION::OCT,
                    prev: 0,
                    cur: 0,
                };
            }
            s if s.contains("bksp") => {
                return Instruction {
                    action: ACTION::BKSP,
                    prev: 0,
                    cur: 0,
                };
            }
            _ => {
                return Instruction {
                    action: ACTION::APP,
                    prev: 0,
                    cur: input.parse().unwrap(),
                };
            }
        }
    }

    fn step(
        current: usize,
        instruction: &Instruction,
        max_display: Option<usize>,
    ) -> Option<usize> {
        let next = match instruction.action {
            ACTION::APP => {
                if current == 0 {
                    instruction.cur
                } else {
                    format!("{}{}", current, instruction.cur).parse().ok()?
                }
            }
            ACTION::REP => current
                .to_string()
                .replace(&instruction.prev.to_string(), &instruction.cur.to_string())
                .parse()
                .ok()?,
            ACTION::BKSP => current / 10,
            ACTION::OCT => format!("{:o}", current).parse().ok()?,
            ACTION::MUL => current.checked_mul(instruction.cur)?,
            ACTION::DIV => current / instruction.cur,
        };

        // Enforce display limit only if one is set
        if let Some(limit) = max_display {
            if next > limit {
                return None;
            }
        }

        Some(next)
    }

    fn find_reachable<R: BufRead>(
        mut reader: R,
        max_presses: Option<usize>,
        max_display: Option<usize>,
    ) -> Result<usize> {
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let instructions: Vec<Instruction> = input
            .replace("[", "")
            .replace("]", "")
            .split(" ")
            .map(parse_ins)
            .collect();

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();

        // Starting display is 0 + 0 button presses
        visited.insert(0);
        queue.push_back((0, 0));

        // do a BFS search
        while let Some((current, presses)) = queue.pop_front() {
            // Stop searching this branch if we've hit the press limit
            if let Some(limit) = max_presses {
                if presses >= limit {
                    continue;
                }
            }
            for ins in &instructions {
                if let Some(next) = step(current, ins, max_display) {
                    // Stop searching this branch if we have visited this number before
                    if visited.insert(next) {
                        queue.push_back((next, presses + 1));
                    }
                }
            }
        }

        Ok(visited.iter().sum())
    }

    //region Part 1
    println!("=== Part 1 ===");

    assert_eq!(
        4268,
        find_reachable(
            BufReader::new("[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes(),),
            Some(3),
            None
        )?
    );
    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = find_reachable(input_file, Some(3), None)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    //region Part 2
    println!("=== Part 2 ===");

    assert_eq!(
        35332647,
        find_reachable(
            BufReader::new("[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes(),),
            None,
            Some(9999)
        )?
    );
    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = find_reachable(input_file, None, Some(9999))?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    Ok(())
}
