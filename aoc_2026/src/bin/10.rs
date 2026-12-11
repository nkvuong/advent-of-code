use anyhow::*;
use aoc_2026::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::read_to_string;
use std::str::FromStr;

const DAY: &str = "10";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

type Pos = (usize, usize);

struct Region {
    grid: Vec<Vec<char>>,
    robots: Vec<Pos>,
    shelters: Vec<Pos>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Mode {
    Individual, // Part 1: move 1 robot per instruction
    Broadcast,  // Part 2: move all robots simultaneously per instruction
}

impl FromStr for Region {
    type Err = anyhow::Error;

    fn from_str(block: &str) -> Result<Self, Self::Err> {
        let mut grid = Vec::new();
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        for (r, line) in block.lines().enumerate() {
            let mut row = Vec::new();
            for (c, ch) in line.chars().enumerate() {
                match ch {
                    '@' => {
                        robots.push((r, c));
                        row.push('.');
                    }
                    'S' => {
                        shelters.push((r, c));
                        row.push('S');
                    }
                    _ => row.push(ch),
                }
            }
            grid.push(row);
        }

        Ok(Self {
            grid,
            robots,
            shelters,
        })
    }
}

impl Region {
    pub fn parse_all(input: String) -> Vec<Self> {
        input
            .replace("\r\n", "\n")
            .trim()
            .split("\n\n")
            .map(|block| block.parse().unwrap())
            .collect()
    }

    // A* algorithm to avoid plain BFS
    fn min_instructions(&self, mode: Mode) -> usize {
        let shelter_dists = self.compute_shelter_dists();
        let mut start = self.robots.clone();
        start.sort_unstable();

        let start_h = Self::heuristic(&start, &shelter_dists, mode);
        let mut g_score = HashMap::from([(start.clone(), 0)]);
        let mut pq = BinaryHeap::from([Reverse((start_h, start_h, 0, start))]);

        while let Some(Reverse((_, _, g, state))) = pq.pop() {
            if g > g_score[&state] {
                continue;
            }
            if state.iter().all(|&(r, c)| self.grid[r][c] == 'S') {
                return g;
            }

            let next_g = g + 1;
            for next_state in self.next_states(&state, mode) {
                if next_g < *g_score.get(&next_state).unwrap_or(&usize::MAX) {
                    let h = Self::heuristic(&next_state, &shelter_dists, mode);
                    if h != usize::MAX {
                        g_score.insert(next_state.clone(), next_g);
                        pq.push(Reverse((next_g + h, h, next_g, next_state)));
                    }
                }
            }
        }

        unreachable!("No valid path to shelters found")
    }


    // generating the next moves
    fn next_states(&self, state: &[Pos], mode: Mode) -> Vec<Vec<Pos>> {
        let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        match mode {
            Mode::Individual => {
                let mut states = Vec::new();
                for i in 0..state.len() {
                    for &(dr, dc) in &dirs {
                        if let Some(pos) = self.step_one(state[i], dr, dc) {
                            if !state.contains(&pos) {
                                let mut next = state.to_vec();
                                next[i] = pos;
                                next.sort_unstable();
                                states.push(next);
                            }
                        }
                    }
                }
                states
            }
            Mode::Broadcast => dirs
                .into_iter()
                .map(|(dr, dc)| self.step_all(state, dr, dc))
                .filter(|next| next != state)
                .collect(),
        }
    }

    // find the next step safely (checking grid boundary & wall)
    fn step_one(&self, (r, c): Pos, dr: isize, dc: isize) -> Option<Pos> {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (*self.grid.get(nr)?.get(nc)? != '#').then_some((nr, nc))
    }

    // moves every robot in the same direction
    fn step_all(&self, state: &[Pos], dr: isize, dc: isize) -> Vec<Pos> {
        let mut ordered = state.to_vec();
        match (dr, dc) {
            (-1, 0) => ordered.sort_by_key(|&(r, _)| r),
            (1, 0) => ordered.sort_by_key(|&(r, _)| Reverse(r)),
            (0, -1) => ordered.sort_by_key(|&(_, c)| c),
            (0, 1) => ordered.sort_by_key(|&(_, c)| Reverse(c)),
            _ => unreachable!(),
        }

        let mut next = Vec::with_capacity(ordered.len());
        for pos in ordered {
            match self.step_one(pos, dr, dc) {
                Some(target) if !next.contains(&target) => next.push(target),
                _ => next.push(pos),
            }
        }
        next.sort_unstable();
        next
    }

    // Run BFS backward from each shelter to calculate the shortest paths from each point to the each of the shelter
    // we use this for A* heuristic, 
    fn compute_shelter_dists(&self) -> Vec<Vec<Vec<usize>>> {
        let (rows, cols) = (self.grid.len(), self.grid[0].len());
        let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        self.shelters
            .iter()
            .map(|&start| {
                let mut dist = vec![vec![usize::MAX; cols]; rows];
                dist[start.0][start.1] = 0;
                let mut q = VecDeque::from([start]);

                while let Some(pos) = q.pop_front() {
                    let d = dist[pos.0][pos.1] + 1;
                    for (dr, dc) in dirs {
                        if let Some(next) = self.step_one(pos, dr, dc) {
                            if dist[next.0][next.1] == usize::MAX {
                                dist[next.0][next.1] = d;
                                q.push_back(next);
                            }
                        }
                    }
                }
                dist
            })
            .collect()
    }

    // In A*, a heuristic h(state) estimates the minimum remaining steps to reach the goal.
    // this must never overestimate
    fn heuristic(robots: &[Pos], dists: &[Vec<Vec<usize>>], mode: Mode) -> usize {
        fn dfs(
            idx: usize,
            used: u128,
            robots: &[Pos],
            dists: &[Vec<Vec<usize>>],
            acc: usize,
            best: &mut usize,
            mode: Mode,
        ) {
            if acc >= *best {
                return;
            }
            if idx == robots.len() {
                *best = acc;
                return;
            }
            let (r, c) = robots[idx];
            for (s, grid) in dists.iter().enumerate() {
                if used & (1 << s) == 0 && grid[r][c] != usize::MAX {
                    let next_acc = match mode {
                        Mode::Individual => acc + grid[r][c],
                        // all robot moves, so the remaining instruction is at least the longest of all robots
                        Mode::Broadcast => acc.max(grid[r][c]),
                    };
                    dfs(
                        idx + 1,
                        used | (1 << s),
                        robots,
                        dists,
                        next_acc,
                        best,
                        mode,
                    );
                }
            }
        }
        // Since no two robots can end on the same shelter, we assign each of the k robots to a distinct shelter, 
        // and try all valid assignments via dfs
        let mut best = usize::MAX;
        dfs(0, 0, robots, dists, 0, &mut best, mode);
        best
    }
}

fn main() -> Result<()> {
    start_day(DAY);
    let input = read_to_string(INPUT_FILE).expect("Failed to read {INPUT_FILE}");
    let regions = Region::parse_all(input);
    let test_regions = Region::parse_all(TEST.to_string());
    //region Part 1
    println!("=== Part 1 ===");
    assert_eq!(
        48384usize,
        test_regions
            .iter()
            .map(|r| r.min_instructions(Mode::Individual))
            .product()
    );

    let result: usize = time_snippet!(
        regions
            .iter()
            .map(|r| r.min_instructions(Mode::Individual))
            .product()
    );
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    assert_eq!(
        11424usize,
        test_regions
            .iter()
            .map(|r| r.min_instructions(Mode::Broadcast))
            .product()
    );

    let result: usize = time_snippet!(
        regions
            .iter()
            .map(|r| r.min_instructions(Mode::Broadcast))
            .product()
    );
    println!("Result = {}", result);
    //endregion

    Ok(())
}
