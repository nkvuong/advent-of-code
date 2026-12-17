use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "08";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");
const INPUT_FILE_2: &str = concatcp!("input/", DAY, "b.txt");

const TEST: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

const TEST2: &str = "\
Seed: abcde
Password start: 100000000000060
Password length: 8
";

fn get_char(seed: &Vec<char>, mut n: usize) -> Option<char> {
    let l = seed.len();

    while n > l {
        // Find which step N created position n, i.e. L + N(N-1)/2 <= n-1 < L + N(N+1)/2
        // Then N = round((1 + sqrt(8d - 7)/2)
        let diff = n - l;
        let step_n = (1 + (8 * diff - 7).isqrt()) / 2;

        // Step N starts writing at L + (N-1)N/2. The N letters being copied start at N, ends at 2N-1
        // The write is backwards, so offset k will come from 2N-1-k
        // for n, the parent index will be 2N-1-(n-Start), which simplifies to L + N(N+3)/2 - n
        // Jump backwards to the parent index: L + N*(N+3)/2 - n
        n = l + (step_n * (step_n + 3)) / 2 - n;
    }

    Some(seed[n - 1])
}

fn solve_password<R: BufRead>(reader: R) -> String {
    let input: Vec<String> = reader.lines().flatten().collect();
    let seed: Vec<char> = input[0].trim_prefix("Seed: ").chars().collect();
    let start: usize = input[1].trim_prefix("Password start: ").parse().unwrap();
    let length: usize = input[2].trim_prefix("Password length: ").parse().unwrap();
    let target_positions: Vec<usize> = (start..start + length).collect();
    let password: String = target_positions
        .iter()
        .filter_map(|&pos| get_char(&seed, pos))
        .collect();
    password
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");
    assert_eq!("dceacbed", solve_password(BufReader::new(TEST.as_bytes())));
    let start = Instant::now();
    println!(
        "Result = {} took {:?}",
        solve_password(BufReader::new(File::open(INPUT_FILE)?)),
        start.elapsed()
    );
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    assert_eq!("edebcaac", solve_password(BufReader::new(TEST2.as_bytes())));
    let start = Instant::now();
    println!(
        "Result = {} took {:?}",
        solve_password(BufReader::new(File::open(INPUT_FILE_2)?)),
        start.elapsed()
    );
    //endregion

    Ok(())
}
