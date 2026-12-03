use anyhow::*;
use aoc_2026::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

const TREE: u8 = b'#';

fn main() -> Result<()> {
    start_day(DAY);

    fn count_squares<R: BufRead>(reader: R, count_rotated: bool) -> Result<usize> {
        // keep a hashset of all the tree locations
        let mut trees = HashSet::new();

        for (r, line) in reader.lines().flatten().enumerate() {
            for (c, byte) in line.bytes().enumerate() {
                if byte == TREE {
                    trees.insert((r as isize, c as isize));
                }
            }
        }

        let mut num_squares = 0;

        for &(r1, c1) in &trees {
            for &(r2, c2) in &trees {
                let dr = r2 - r1;
                let dc = c2 - c1;

                // only consider positive deltas to avoid duplicates
                if dr <= 0 || dc < 0 || (!count_rotated && dc > 0) {
                    continue;
                }
                // check if the other corners are also trees
                if trees.contains(&(r1 - dc, c1 + dr)) && trees.contains(&(r2 - dc, c2 + dr)) {
                    num_squares += 1;
                }
            }
        }

        Ok(num_squares)
    }

    //region Part 1
    println!("=== Part 1 ===");

    assert_eq!(5, count_squares(BufReader::new(TEST.as_bytes()), false)?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(count_squares(input_file, false)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("=== Part 2 ===");

    assert_eq!(6, count_squares(BufReader::new(TEST.as_bytes()), true)?);
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(count_squares(input_file, true)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
