use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "04";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

const TEST2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

const WILDCARD: char = '?';

fn main() -> Result<()> {
    start_day(DAY);

    fn find_repeating_substr(s: String) -> usize {
        let chars: Vec<char> = s.chars().collect();
        let n = chars.len();

        if n == 0 {
            return 0;
        }

        // Try every possible period length from 1 to n
        for len in 1..=n {
            let mut pattern = vec![WILDCARD; len];
            let mut valid = true;

            for (i, &ch) in chars.iter().enumerate() {
                let p_idx = i % len;

                if ch == WILDCARD {
                    continue;
                }

                if pattern[p_idx] == WILDCARD {
                    // Lock in the concrete character for this position in the pattern
                    pattern[p_idx] = ch;
                } else if pattern[p_idx] != ch {
                    // Conflict found; this period length doesn't work
                    valid = false;
                    break;
                }
            }

            if valid {
                return len;
            }
        }

        0
    }

    fn count_instructions<R: BufRead>(reader: R, strip_newline: bool) -> Result<usize> {
        let mut num_ins = 0;
        let documents: Vec<String> = reader.lines().flatten().collect();
        if strip_newline {
            return Ok(find_repeating_substr(documents.join("")));
        }
        for barcode in documents {
            num_ins += find_repeating_substr(barcode);
        }
        Ok(num_ins)
    }

    //region Part 1
    println!("=== Part 1 ===");

    assert_eq!(
        16,
        count_instructions(BufReader::new(TEST.as_bytes()), false)?
    );
    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = count_instructions(input_file, false)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    //region Part 2
    println!("=== Part 2 ===");

    assert_eq!(
        16,
        count_instructions(BufReader::new(TEST2.as_bytes()), true)?
    );
    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = count_instructions(input_file, true)?;
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    Ok(())
}
