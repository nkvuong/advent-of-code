use anyhow::*;
use aoc_2026::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::{Add, Sub};

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
struct Coord {
    x: isize,
    y: isize,
}

impl Add for Coord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl Sub for Coord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self { x: self.x - rhs.x, y: self.y - rhs.y }
    }
}

struct Graph {
    ids: Vec<usize>,            // dense index -> original node ID
    idx_of: HashMap<usize, usize>, // original node ID -> dense index
    edges: Vec<Vec<usize>>,     // dense adjacency list
}

impl Graph {
    fn from_reader<R: BufRead>(reader: R) -> Self {
        let mut raw: HashMap<usize, HashSet<usize>> = HashMap::new();
        for line in reader.lines().map_while(Result::ok) {
            let nodes: Vec<usize> = line
                .split(&['-', ','])
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            if let Some((&u, rest)) = nodes.split_first() {
                for &v in rest {
                    raw.entry(u).or_default().insert(v);
                    raw.entry(v).or_default().insert(u);
                }
            }
        }

        // Sort by degree descending so Part 1 finds the center immediately
        let mut ids: Vec<usize> = raw.keys().copied().collect();
        ids.sort_unstable_by_key(|u| std::cmp::Reverse(raw[u].len()));

        let idx_of: HashMap<usize, usize> = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        let edges = ids
            .iter()
            .map(|id| raw[id].iter().map(|v| idx_of[v]).collect())
            .collect();

        Self { ids, idx_of, edges }
    }

    fn has_edge(&self, u: usize, v: usize) -> bool {
        self.edges[u].contains(&v)
    }

    fn find_middle(&self) -> usize {
        let n = self.ids.len();
        let mut visited = vec![0usize; n];
        let mut queue = VecDeque::with_capacity(n);
        let mut best = (usize::MAX, usize::MAX); // (min_eccentricity, original_id)

        for start in 0..n {
            let token = start + 1;
            visited[start] = token;
            queue.clear();
            queue.push_back((start, 0));
            let mut ecc = 0;

            while let Some((u, d)) = queue.pop_front() {
                if d > best.0 {
                    ecc = usize::MAX;
                    break;
                }
                ecc = d;
                for &v in &self.edges[u] {
                    if visited[v] != token {
                        visited[v] = token;
                        queue.push_back((v, d + 1));
                    }
                }
            }
            best = best.min((ecc, self.ids[start]));
        }
        best.1
    }

    fn solve_coord(&self, anchors: &[(usize, Coord)], target_id: usize) -> Option<Coord> {
        let start = *self.idx_of.get(&anchors[0].0)?;
        let target = *self.idx_of.get(&target_id)?;
        let start_pos = anchors[0].1;
        let nbrs = &self.edges[start];

        let dirs = [
            Coord { x: 1, y: 0 },
            Coord { x: -1, y: 0 },
            Coord { x: 0, y: 1 },
            Coord { x: 0, y: -1 },
        ];

        // Check if two neighbors of `start` share a 4-cycle corner (meaning they are orthogonal)
        let share_cycle = |a: usize, b: usize| {
            self.edges[a].iter().any(|&w| w != start && self.has_edge(b, w))
        };

        let ortho = (0..nbrs.len()).find_map(|i| {
            ((i + 1)..nbrs.len())
                .find(|&j| share_cycle(nbrs[i], nbrs[j]))
                .map(|j| (nbrs[i], nbrs[j]))
        });

        let mut pos = vec![None; self.ids.len()];
        let mut queue = VecDeque::with_capacity(self.ids.len());

        // for each of the 8 direction, propagate the coordinates across the grid using BFS
        for &d0 in &dirs {
            for &d1 in &dirs {
                if d0.x * d1.x + d0.y * d1.y != 0 {
                    continue;
                }

                pos.fill(None);
                queue.clear();
                pos[start] = Some(start_pos);

                if let Some((n0, n1)) = ortho {
                    for &n in nbrs {
                        let d = if n == n0 {
                            d0
                        } else if n == n1 {
                            d1
                        } else if share_cycle(n, n0) {
                            Coord { x: -d1.x, y: -d1.y }
                        } else {
                            Coord { x: -d0.x, y: -d0.y }
                        };
                        pos[n] = Some(start_pos + d);
                        queue.push_back(n);
                    }
                } else if let Some(&n0) = nbrs.first() {
                    pos[n0] = Some(start_pos + d0);
                    queue.push_back(n0);
                }

                while let Some(a) = queue.pop_front() {
                    let pa = pos[a].unwrap();
                    for &u in &self.edges[a] {
                        let Some(pu) = pos[u] else { continue };
                        for &w in &self.edges[a] {
                            if w == u || pos[w].is_some() {
                                continue;
                            }
                            let next_pos = if let Some(&b) = self.edges[u]
                                .iter()
                                .find(|&&b| b != a && self.has_edge(w, b))
                            {
                                let Some(pb) = pos[b] else { continue };
                                pa + pb - pu
                            } else {
                                pa + (pa - pu)
                            };
                            pos[w] = Some(next_pos);
                            queue.push_back(w);
                        }
                    }
                }

                // if anchors land on their expected (x, y) coordinates, it is correct
                if anchors.iter().all(|&(id, expected)| {
                    self.idx_of.get(&id).and_then(|&i| pos[i]) == Some(expected)
                }) {
                    return pos[target];
                }
            }
        }
        None
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");
    let test_graph = Graph::from_reader(BufReader::new(TEST.as_bytes()));
    assert_eq!(6, test_graph.find_middle());

    let graph = Graph::from_reader(BufReader::new(File::open(INPUT_FILE)?));
    let center = time_snippet!(graph.find_middle());
    println!("Result = {}", center);
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    let test_anchors = [
        (1, Coord { x: 11, y: 20 }),
        (2, Coord { x: 10, y: 22 }),
        (3, Coord { x: 12, y: 20 }),
    ];
    assert_eq!(
        Some(Coord { x: 12, y: 22 }),
        test_graph.solve_coord(&test_anchors, 7)
    );

    let anchors = [
        (1, Coord { x: 47, y: 30 }),
        (2, Coord { x: 29, y: 59 }),
        (3, Coord { x: 56, y: 35 }),
    ];
    let pos = time_snippet!(graph.solve_coord(&anchors, 2026));
    println!("Result = {:?}", pos);
    //endregion

    Ok(())
}
