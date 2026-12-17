use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::time::Instant;

const DAY: &str = "12";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

const INF: u64 = u64::MAX / 4;
type Matrix = [[u64; 4]; 4];

struct Schematic {
    rooms: HashMap<char, (Vec<Vec<char>>, Vec<Vec<char>>)>,
    doors: [usize; 4], // [Top, Bottom, Left, Right]
}

impl Schematic {
    fn parse(input: &str) -> Self {
        let lines: Vec<&str> = input
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let mut rooms = HashMap::new();
        let mut i = 0;

        while i < lines.len() {
            let name = lines[i].chars().nth(6).unwrap();
            let n = lines[i + 1].len();
            let rec = lines[i + 1..i + 1 + n]
                .iter()
                .map(|s| s.chars().collect())
                .collect();
            let mun:Vec<Vec<char>> = lines[i + 1 + n..i + 1 + 2 * n]
                .iter()
                .map(|s| s.chars().collect())
                .collect();
            rooms.insert(name, (rec, mun));
            i += 1 + 2 * n;
        }

        let mun = &rooms[&'T'].1;
        let n = mun.len();
        let doors = [
            (0..n).find(|&c| mun[0][c] == '.').unwrap(),
            (0..n).find(|&c| mun[n - 1][c] == '.').unwrap(),
            (0..n).find(|&r| mun[r][0] == '.').unwrap(),
            (0..n).find(|&r| mun[r][n - 1] == '.').unwrap(),
        ];

        Self { rooms, doors }
    }

    fn eval_grid(&self, grid: &[Vec<char>], tables: &HashMap<char, Matrix>) -> Matrix {
        let m = grid.len();
        let outer = [
            (0, self.doors[0], 0),
            (m - 1, self.doors[1], 1),
            (self.doors[2], 0, 2),
            (self.doors[3], m - 1, 3),
        ];
        let mut result = [[INF; 4]; 4];

        for (start_side, &(sr, sc, s_dir)) in outer.iter().enumerate() {
            let mut dist = vec![vec![[INF; 4]; m]; m];
            dist[sr][sc][s_dir] = 0;

            let mut changed = true;
            while changed {
                changed = false;
                for r in 0..m {
                    for c in 0..m {
                        let mat = &tables[&grid[r][c]];
                        for d1 in 0..4 {
                            let base = dist[r][c][d1];
                            if base >= INF {
                                continue;
                            }

                            for d2 in 0..4 {
                                if base + mat[d1][d2] < dist[r][c][d2] {
                                    dist[r][c][d2] = base + mat[d1][d2];
                                    changed = true;
                                }
                            }

                            let adj = match d1 {
                                0 if r > 0 => Some((r - 1, c, 1)),
                                1 if r + 1 < m => Some((r + 1, c, 0)),
                                2 if c > 0 => Some((r, c - 1, 3)),
                                3 if c + 1 < m => Some((r, c + 1, 2)),
                                _ => None,
                            };
                            if let Some((nr, nc, nd)) = adj {
                                if base + 1 < dist[nr][nc][nd] {
                                    dist[nr][nc][nd] = base + 1;
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }

            for (end_side, &(er, ec, e_dir)) in outer.iter().enumerate() {
                result[start_side][end_side] = dist[er][ec][e_dir];
            }
        }
        result
    }

    fn shortest_path(&self, expansions: usize) -> u64 {
        let mut tables = HashMap::from([('.', [[0; 4]; 4]), ('#', [[INF; 4]; 4])]);

        // Mundane deployment
        tables = self
            .rooms
            .iter()
            .map(|(&k, (_, mun))| (k, self.eval_grid(mun, &tables)))
            .collect();

        // Recursive expansions + initial T expansion
        for _ in 0..=expansions {
            tables = self
                .rooms
                .iter()
                .map(|(&k, (rec, _))| (k, self.eval_grid(rec, &tables)))
                .collect();
        }

        tables[&'T'][2][3]
    }
}

fn main() -> Result<()> {
    start_day(DAY);
    let input = read_to_string(INPUT_FILE).expect("Failed to read {INPUT_FILE}");
    let schematic = Schematic::parse(&input);
    let test_schematic = Schematic::parse(TEST);
    assert_eq!(19472200, test_schematic.shortest_path(8));
    println!("0 expansions: {}", schematic.shortest_path(0));
    let start = Instant::now();
    println!("8 expansions: {} took {:?}", schematic.shortest_path(8), start.elapsed());

    Ok(())
}
