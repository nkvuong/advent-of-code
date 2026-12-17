use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn answer<R: BufRead>(reader: R, desc: bool) -> Result<usize> {
        let mut counts = HashMap::new();
        for line in reader.lines() {
            let num: usize = line?.trim().parse().unwrap();
            *counts.entry(num).or_insert(0) += 1;
        }
        let mut pairs: Vec<_> = counts.into_iter().collect();
        pairs.sort_by_key(|p| p.1);
        if !desc {
            pairs.reverse();
        }

        Ok(pairs.iter().take(3).map(|p| p.0).product())
    }

    assert_eq!(186276, answer(BufReader::new(TEST.as_bytes()), false)?);
    assert_eq!(193050, answer(BufReader::new(TEST.as_bytes()), true)?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let start = Instant::now();
    let result = answer(input_file, false)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let start = Instant::now();
    let result = answer(input_file, true)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    Ok(())
}
