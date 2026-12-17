use anyhow::*;
use aoc_2026::*;
use const_format::concatcp;
use std::fs::read_to_string;
use std::ops::RangeInclusive;
use std::str::FromStr;
use std::time::Instant;

const DAY: &str = "11";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

#[derive(Debug)]
struct Condition {
    comp: char,
    num: i128,
}
impl Condition {
    fn is_satisfied(&self, acc: i128) -> bool {
        match self.comp {
            '>' => acc > self.num,
            '<' => acc < self.num,
            _ => unreachable!(),
        }
    }
}

impl FromStr for Condition {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let rest = s
            .strip_prefix("acc ")
            .context("Expected 'acc ' in condition")?;
        let (comp_str, num_str) = rest.split_once(' ').context("Invalid condition format")?;
        let comp = comp_str.chars().next().context("Missing operator")?;
        Ok(Self {
            comp,
            num: num_str.parse()?,
        })
    }
}

#[derive(Debug)]
enum Instruction {
    Add { num: i128, cond: Option<Condition> },
    Subtract { num: i128, cond: Option<Condition> },
}

impl Instruction {
    fn cond(&self) -> Option<&Condition> {
        match self {
            Self::Add { cond, .. } | Self::Subtract { cond, .. } => cond.as_ref(),
        }
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(line: &str) -> Result<Self> {
        let (op_part, cond) = match line.split_once(" if ") {
            Some((op, c)) => (op, Some(c.parse()?)),
            None => (line, None),
        };

        let rhs = op_part
            .strip_prefix("acc = ")
            .context("Expected 'acc = ' prefix")?;

        if let Some(num) = rhs.strip_prefix("acc + ") {
            Ok(Self::Add {
                num: num.parse()?,
                cond,
            })
        } else if let Some(num) = rhs.strip_suffix(" - acc") {
            Ok(Self::Subtract {
                num: num.parse()?,
                cond,
            })
        } else {
            bail!("Invalid instruction: {line}")
        }
    }
}

impl Instruction {
    fn parse_all(input: String) -> Vec<Self> {
        input.lines().map(|ins| ins.parse().unwrap()).collect()
    }
}

fn exec_instructions(instructions: &[Instruction]) -> i128 {
    instructions.iter().fold(2026, |acc, inst| {
        if inst.cond().is_none_or(|c| c.is_satisfied(acc)) {
            match inst {
                Instruction::Add { num, .. } => acc + num,
                Instruction::Subtract { num, .. } => num - acc,
            }
        } else {
            acc
        }
    })
}

fn reverse_instructions(instructions: &[Instruction]) -> u128 {
    let mut ranges = vec![2026..=2026];

    for inst in instructions.iter().rev() {
        let mut next = Vec::with_capacity(ranges.len() * 2);

        for r in ranges {
            // 1. Condition was FALSE: `acc` stayed the same
            next.extend(clip(r.clone(), inst.cond(), false));

            // 2. Condition was TRUE: undo the math operation, then check condition
            let prev = match inst {
                Instruction::Add { num, .. } => (r.start() - num)..=(r.end() - num),
                Instruction::Subtract { num, .. } => (num - r.end())..=(num - r.start()),
            };
            next.extend(clip(prev, inst.cond(), true));
        }

        ranges = merge(next);
    }

    ranges
        .into_iter()
        .map(|r| (r.end() - r.start() + 1) as u128)
        .sum()
}

fn clip(
    r: RangeInclusive<i128>,
    cond: Option<&Condition>,
    want: bool,
) -> Option<RangeInclusive<i128>> {
    let Some(c) = cond else {
        return want.then_some(r); // Unconditional instructions are always true, never false
    };

    let (mut start, mut end) = r.into_inner();
    match (c.comp, want) {
        ('>', true) => start = start.max(c.num + 1),
        ('>', false) => end = end.min(c.num),
        ('<', true) => end = end.min(c.num - 1),
        ('<', false) => start = start.max(c.num),
        _ => unreachable!(),
    }
    (start <= end).then_some(start..=end)
}

fn merge(mut ranges: Vec<RangeInclusive<i128>>) -> Vec<RangeInclusive<i128>> {
    ranges.sort_unstable_by_key(|r| *r.start());
    ranges.into_iter().fold(Vec::new(), |mut acc, r| {
        if let Some(last) = acc.last_mut()
            && *r.start() <= *last.end() + 1
        {
            *last = *last.start()..=(*last.end()).max(*r.end());
        } else {
            acc.push(r);
        }
        acc
    })
}

fn main() -> Result<()> {
    start_day(DAY);
    let input = read_to_string(INPUT_FILE).expect("Failed to read {INPUT_FILE}");
    let instructions = Instruction::parse_all(input);
    let test_instructions = Instruction::parse_all(TEST.to_string());

    //region Part 1
    println!("=== Part 1 ===");
    assert_eq!(3545, exec_instructions(&test_instructions));
    let start = Instant::now();
    println!(
        "Result = {} took {:?}",
        exec_instructions(&instructions),
        start.elapsed()
    );
    //endregion

    //region Part 2
    println!("=== Part 2 ===");
    assert_eq!(40, reverse_instructions(&test_instructions));
    let start = Instant::now();
    println!(
        "Result = {} took {:?}",
        reverse_instructions(&instructions),
        start.elapsed()
    );
    //endregion

    Ok(())
}
