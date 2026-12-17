use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn main() -> Result<()> {
    start_day(DAY);

    fn walk_distance<I: Iterator<Item = (usize, usize)>>(steps: I) -> usize {
        let (_, distance) = steps.filter(|&(_, count)| count > 0).fold(
            (0, 0),
            |(pos, dist), (new_pos, count)| {
                let first_step = (new_pos + 5 - pos) % 6 + 1;
                let extra_laps = 6 * (count - 1);
                (new_pos, dist + first_step + extra_laps)
            },
        );
        distance
    }

    fn parse_waypoints<R: BufRead>(reader: R) -> impl Iterator<Item = usize> {
        reader
            .bytes()
            .flatten()
            .filter_map(|b| b"roygbv".iter().position(|&x| x == b))
    }
    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let steps = parse_waypoints(reader).map(|pos| (pos, 1));
        Ok(walk_distance(steps))
    }

    assert_eq!(16, part1(BufReader::new("obbvb".as_bytes()))?);
    assert_eq!(35, part1(BufReader::new("vvvvvv".as_bytes()))?);

    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = part1(input_file)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    //region Part 2
    println!("=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let counts = parse_waypoints(reader).fold([0; 6], |mut counts, pos| {
            counts[pos] += 1;
            counts
        });

        // Visit in r -> v -> b -> g -> y -> o order
        let sorted_order = [0, 5, 4, 3, 2, 1];
        let steps = sorted_order.into_iter().map(|pos| (pos, counts[pos]));
        Ok(walk_distance(steps))
    }

    assert_eq!(32, part2(BufReader::new("rybryb".as_bytes()))?);
    assert_eq!(33, part2(BufReader::new("vrvbvg".as_bytes()))?);
    assert_eq!(103, part2(BufReader::new("roygbvroygbvroygbv".as_bytes()))?);

    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = part2(input_file)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    Ok(())
}
