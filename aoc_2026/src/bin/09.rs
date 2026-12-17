use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

const DAY: &str = "09";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

#[derive(Clone)]
struct Board {
    rows: usize,
    cols: usize,
    trace_cells: usize,
    blocked: Vec<Vec<bool>>,
    // h_edge[r][c]: edge between (r, c) and (r, c+1)
    h_edge: Vec<Vec<Option<bool>>>,
    // v_edge[r][c]: edge between (r, c) and (r+1, c)
    v_edge: Vec<Vec<Option<bool>>>,
}

impl Board {
    fn from_input<R: BufRead>(reader: R) -> Self {
        let grid: Vec<Vec<char>> = reader
            .lines()
            .flatten()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().chars().collect())
            .collect();
        let (rows, cols) = (grid.len(), grid[0].len());
        let blocked: Vec<Vec<bool>> = grid
            .iter()
            .map(|r| r.iter().map(|&c| c == '#').collect())
            .collect();
        let trace_cells = blocked.iter().flatten().filter(|&&b| !b).count();

        let mut board = Self {
            rows,
            cols,
            trace_cells,
            blocked,
            h_edge: vec![vec![None; cols + 1]; rows],
            v_edge: vec![vec![None; cols]; rows + 1],
        };

        // Border edges and edges touching '#' are always false
        for r in 0..rows {
            board.h_edge[r][0] = Some(false);
            board.h_edge[r][cols] = Some(false);
            for c in 0..cols {
                if board.blocked[r][c] {
                    board.h_edge[r][c] = Some(false);
                    board.h_edge[r][c + 1] = Some(false);
                    board.v_edge[r][c] = Some(false);
                    board.v_edge[r + 1][c] = Some(false);
                }
            }
        }
        for c in 0..cols {
            board.v_edge[0][c] = Some(false);
            board.v_edge[rows][c] = Some(false);
        }

        // Pre-fill edges for known trace characters
        for r in 0..rows {
            for c in 0..cols {
                let dirs = match grid[r][c] {
                    '|' => Some((true, true, false, false)),
                    '-' => Some((false, false, true, true)),
                    'F' => Some((false, true, false, true)),
                    '7' => Some((false, true, true, false)),
                    'L' => Some((true, false, false, true)),
                    'J' => Some((true, false, true, false)),
                    _ => None,
                };
                if let Some((u, d, l, ri)) = dirs {
                    board.v_edge[r][c] = Some(u);
                    board.v_edge[r + 1][c] = Some(d);
                    board.h_edge[r][c] = Some(l);
                    board.h_edge[r][c + 1] = Some(ri);
                }
            }
        }
        board
    }

    fn tile_at(&self, r: usize, c: usize) -> char {
        if self.blocked[r][c] {
            return '#';
        }
        match (
            self.v_edge[r][c],
            self.v_edge[r + 1][c],
            self.h_edge[r][c],
            self.h_edge[r][c + 1],
        ) {
            (Some(true), Some(true), Some(false), Some(false)) => '|',
            (Some(false), Some(false), Some(true), Some(true)) => '-',
            (Some(false), Some(true), Some(false), Some(true)) => 'F',
            (Some(false), Some(true), Some(true), Some(false)) => '7',
            (Some(true), Some(false), Some(false), Some(true)) => 'L',
            (Some(true), Some(false), Some(true), Some(false)) => 'J',
            _ => '.',
        }
    }

    fn propagate(&mut self, single_circuit: bool) -> bool {
        loop {
            let mut changed = false;

            // 1. Degree-2 rule: every non-blocked cell must have 2 true and 2 false edges
            for r in 0..self.rows {
                for c in 0..self.cols {
                    if self.blocked[r][c] {
                        continue;
                    }
                    let edges = [
                        self.v_edge[r][c],
                        self.v_edge[r + 1][c],
                        self.h_edge[r][c],
                        self.h_edge[r][c + 1],
                    ];
                    let trues = edges.iter().filter(|&&e| e == Some(true)).count();
                    let falses = edges.iter().filter(|&&e| e == Some(false)).count();

                    if trues > 2 || falses > 2 {
                        return false;
                    }
                    if trues + falses < 4 && (trues == 2 || falses == 2) {
                        let fill = Some(falses == 2);
                        if self.v_edge[r][c].is_none() {
                            self.v_edge[r][c] = fill;
                        }
                        if self.v_edge[r + 1][c].is_none() {
                            self.v_edge[r + 1][c] = fill;
                        }
                        if self.h_edge[r][c].is_none() {
                            self.h_edge[r][c] = fill;
                        }
                        if self.h_edge[r][c + 1].is_none() {
                            self.h_edge[r][c + 1] = fill;
                        }
                        changed = true;
                    }
                }
            }

            // 2. Single-circuit check via Union-Find on `Some(true)` edges
            if single_circuit {
                let n = self.rows * self.cols;
                let mut parent: Vec<usize> = (0..n).collect();
                let mut size = vec![1usize; n];
                let find = |parent: &mut Vec<usize>, mut x: usize| {
                    while parent[x] != x {
                        parent[x] = parent[parent[x]];
                        x = parent[x];
                    }
                    x
                };
                let union = |parent: &mut Vec<usize>, size: &mut Vec<usize>, a: usize, b: usize| {
                    let (ra, rb) = (find(parent, a), find(parent, b));
                    if ra != rb {
                        parent[rb] = ra;
                        size[ra] += size[rb];
                        false
                    } else {
                        true // Closed a cycle!
                    }
                };

                for r in 0..self.rows {
                    for c in 0..self.cols {
                        let idx = r * self.cols + c;
                        if self.h_edge[r][c + 1] == Some(true)
                            && union(&mut parent, &mut size, idx, idx + 1)
                            && size[find(&mut parent, idx)] != self.trace_cells
                        {
                            return false; // Premature loop
                        }
                        if self.v_edge[r + 1][c] == Some(true)
                            && union(&mut parent, &mut size, idx, idx + self.cols)
                            && size[find(&mut parent, idx)] != self.trace_cells
                        {
                            return false; // Premature loop
                        }
                    }
                }

                // 3. Subtour lookahead: forbid any `None` edge whose endpoints already share a root
                for r in 0..self.rows {
                    for c in 0..self.cols {
                        let idx = r * self.cols + c;
                        if self.h_edge[r][c + 1].is_none() {
                            let ra = find(&mut parent, idx);
                            if ra == find(&mut parent, idx + 1) && size[ra] != self.trace_cells {
                                self.h_edge[r][c + 1] = Some(false);
                                changed = true;
                            }
                        }
                        if self.v_edge[r + 1][c].is_none() {
                            let ra = find(&mut parent, idx);
                            if ra == find(&mut parent, idx + self.cols)
                                && size[ra] != self.trace_cells
                            {
                                self.v_edge[r + 1][c] = Some(false);
                                changed = true;
                            }
                        }
                    }
                }
            }

            if !changed {
                return true;
            }
        }
    }

    fn print_time(&self) -> usize {
        let mut total = 0;
        for r in 0..self.rows {
            for c in 0..self.cols {
                let base = match self.tile_at(r, c) {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                if base > 0 {
                    total += base * (1 + r + 1000 * c);
                }
            }
        }
        total
    }

    fn solve(mut self) -> Option<Board> {
        if !self.propagate(true) {
            return None;
        }

        // DFS, branch on the first unknown edge (`None`)
        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.h_edge[r][c + 1].is_none() {
                    for val in [true, false] {
                        let mut next = self.clone();
                        next.h_edge[r][c + 1] = Some(val);
                        if let Some(sol) = next.solve() {
                            return Some(sol);
                        }
                    }
                    return None;
                }
                if self.v_edge[r + 1][c].is_none() {
                    for val in [true, false] {
                        let mut next = self.clone();
                        next.v_edge[r + 1][c] = Some(val);
                        if let Some(sol) = next.solve() {
                            return Some(sol);
                        }
                    }
                    return None;
                }
            }
        }
        Some(self)
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    let test_board = Board::from_input(BufReader::new(TEST.as_bytes()));
    let board = Board::from_input(BufReader::new(File::open(INPUT_FILE)?));

    //region Part 1
    println!("=== Part 1 ===");
    let mut p1 = test_board.clone();
    let _ = p1.propagate(false);
    assert_eq!(290521, p1.print_time());
    let start = Instant::now();
    p1 = board.clone();
    let _ = p1.propagate(false);
    let result = p1.print_time();
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    assert_eq!(662985, test_board.solve().unwrap().print_time());
    let start = Instant::now();
    let result = board.solve().unwrap().print_time();
    println!("Result = {} took {:?}", result, start.elapsed());
    //endregion

    Ok(())
}
