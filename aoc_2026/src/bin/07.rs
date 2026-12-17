use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    At {
        name: String,
        loc: Coord,
    },
    Between {
        name: String,
        others: Vec<String>,
    },
    From {
        name: String,
        offset: Coord,
        others: Vec<String>,
    },
}

impl Instruction {
    fn parse(input: String) -> Option<Self> {
        // Splitting once on " is " avoids repeating that work across every branch
        let (name, rest) = input.split_once(" is ")?;
        let name = name.trim().to_string();

        if let Some(loc) = rest.strip_prefix("at ") {
            Some(Self::At {
                name,
                loc: Coord::from_string(loc),
            })
        } else if let Some(between) = rest.strip_prefix("between ") {
            Some(Self::Between {
                name,
                others: between.split(" and ").map(str::to_string).collect(),
            })
        } else if let Some((loc, others)) = rest.split_once(" from ") {
            Some(Self::From {
                name,
                offset: Coord::from_string(loc),
                others: others.split(" and ").map(str::to_string).collect(),
            })
        } else {
            None
        }
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    fn solve_1d(
        num_vars: usize,
        equations: &[(Vec<(usize, f64)>, f64)],
        target_idx: usize,
    ) -> Option<isize> {
        let rows = equations.len();
        let cols = num_vars + 1;
        let mut mat = vec![vec![0.0_f64; cols]; rows];

        for (r, (terms, rhs)) in equations.iter().enumerate() {
            for &(var_idx, coeff) in terms {
                mat[r][var_idx] += coeff;
            }
            mat[r][num_vars] = *rhs;
        }

        // Gauss-Jordan elimination to Reduced Row Echelon Form (RREF)
        let mut pivot_row = 0;
        let mut pivot_col_for_row = vec![None; rows];

        for col in 0..num_vars {
            // Find best pivot for numerical stability
            let mut best_row = None;
            let mut max_val = 1e-9;
            for r in pivot_row..rows {
                if mat[r][col].abs() > max_val {
                    max_val = mat[r][col].abs();
                    best_row = Some(r);
                }
            }

            if let Some(r) = best_row {
                mat.swap(pivot_row, r);
                let pivot_val = mat[pivot_row][col];
                for c in col..cols {
                    mat[pivot_row][c] /= pivot_val;
                }
                for other_r in 0..rows {
                    if other_r != pivot_row && mat[other_r][col].abs() > 1e-9 {
                        let factor = mat[other_r][col];
                        for c in col..cols {
                            mat[other_r][c] -= factor * mat[pivot_row][c];
                        }
                    }
                }
                pivot_col_for_row[pivot_row] = Some(col);
                pivot_row += 1;
            }
        }

        // Check the row where `target_idx` is the pivot
        for r in 0..pivot_row {
            if pivot_col_for_row[r] == Some(target_idx) {
                // Ensure no free variables remain in this row
                let has_free_vars = ((target_idx + 1)..num_vars).any(|c| mat[r][c].abs() > 1e-6);
                if !has_free_vars {
                    return Some(mat[r][num_vars].round() as isize);
                }
            }
        }

        None
    }

    fn find_item<R: BufRead>(reader: R, item: &str) -> Option<Coord> {
        let instructions: Vec<Instruction> = reader
            .lines()
            .flatten()
            .filter_map(Instruction::parse)
            .collect();

        // Map every unique point name to a variable index `0..N`
        let mut ids: HashMap<String, usize> = HashMap::new();
        let mut get_id = |name: &str| -> usize {
            let next = ids.len();
            *ids.entry(name.to_string()).or_insert(next)
        };

        let mut eqs_x = Vec::new();
        let mut eqs_y = Vec::new();

        for ins in &instructions {
            match ins {
                Instruction::At { name, loc } => {
                    let n = get_id(name);
                    eqs_x.push((vec![(n, 1.0)], loc.x as f64));
                    eqs_y.push((vec![(n, 1.0)], loc.y as f64));
                }
                Instruction::From {
                    name,
                    offset,
                    others,
                } => {
                    let n = get_id(name);
                    let b = get_id(&others[0]);
                    eqs_x.push((vec![(n, 1.0), (b, -1.0)], offset.x as f64));
                    eqs_y.push((vec![(n, 1.0), (b, -1.0)], offset.y as f64));
                }
                Instruction::Between { name, others } => {
                    let m = get_id(name);
                    let a = get_id(&others[0]);
                    let b = get_id(&others[1]);
                    eqs_x.push((vec![(m, 2.0), (a, -1.0), (b, -1.0)], 0.0));
                    eqs_y.push((vec![(m, 2.0), (a, -1.0), (b, -1.0)], 0.0));
                }
            }
        }

        let target_idx = *ids.get(item)?;
        let x = solve_1d(ids.len(), &eqs_x, target_idx)?;
        let y = solve_1d(ids.len(), &eqs_y, target_idx)?;

        Some(Coord { x, y })
    }

    //region Part 1
    println!("=== Part 1 ===");
    assert_eq!(
        Some(Coord { x: 10185, y: 13797 }),
        find_item(BufReader::new(TEST.as_bytes()), "SHOVEL")
    );
    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = find_item(input_file, "SHOVEL");
    println!("Result = {} took {:?}", result.unwrap(), start.elapsed());
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    let start = Instant::now();
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = find_item(input_file, "X");
    println!("Result = {} took {:?}", result.unwrap(), start.elapsed());
    //endregion

    Ok(())
}
