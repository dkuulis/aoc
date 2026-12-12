use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashSet;

const DAY: &str = "11";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

struct Instruction {
    operation: Operation,
    condition: Condition,
}

enum Operation {
    Addition(i64),
    Reduction(i64),
}

enum Condition {
    Always,
    GreaterThan(i64),
    LessThan(i64),
}

fn parse_line(input: &str) -> Result<Instruction> {
    let command = input.strip_prefix("acc = ").expect(" missing acc command");

    let (operation, condition) = command.split_once(" if acc ").unwrap_or((command, "="));

    let operation = if let Some(a) = operation.strip_prefix("acc + ") {
        Operation::Addition(a.parse()?)
    } else if let Some(a) = operation.strip_suffix(" - acc") {
        Operation::Reduction(a.parse()?)
    } else {
        unreachable!();
    };

    let condition = if let Some(a) = condition.strip_prefix("> ") {
        Condition::GreaterThan(a.parse()?)
    } else if let Some(a) = condition.strip_prefix("< ") {
        Condition::LessThan(a.parse()?)
    } else {
        Condition::Always
    };

    Ok(Instruction { operation, condition })
}

fn execute(instructions: &[Instruction], init: i64) -> i64 {
    let mut acc = init;

    for i in instructions {
        let skip = match i.condition {
            Condition::Always => false,
            Condition::GreaterThan(value) => acc <= value,
            Condition::LessThan(value) => acc >= value,
        };
        if skip {
            continue;
        }
        acc = match i.operation {
            Operation::Addition(value) => acc + value,
            Operation::Reduction(value) => value - acc,
        };
    }

    acc
}

fn backwards(instructions: &[Instruction], init: i64) -> HashSet<i64> {
    let mut results = HashSet::from([init]);

    for i in instructions.iter().rev() {
        let mut updated = HashSet::<i64>::new();
        for &acc in &results {
            let previous = match i.operation {
                Operation::Addition(value) => acc - value,
                Operation::Reduction(value) => value - acc,
            };
            match i.condition {
                Condition::Always => {
                    updated.insert(previous);
                }
                Condition::GreaterThan(value) => {
                    if previous > value {
                        updated.insert(previous);
                    }
                    if acc <= value {
                        updated.insert(acc);
                    }
                }
                Condition::LessThan(value) => {
                    if previous < value {
                        updated.insert(previous);
                    }
                    if acc >= value {
                        updated.insert(acc);
                    }
                }
            }
        }
        results = updated;
    }

    results
}

fn parse(data: &[String]) -> Result<Vec<Instruction>> {
    data.iter().map(|line| parse_line(line)).collect()
}

fn part1(instructions: &[Instruction]) -> i64 {
    execute(instructions, 2026)
}

fn part2(instructions: &[Instruction]) -> usize {
    backwards(instructions, 2026).len()
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample);
    assert_eq!(3545, actual, "sample");

    let result = time_snippet!(part1(&input));
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let actual = part2(&sample);
    assert_eq!(40, actual);

    let result = time_snippet!(part2(&input));
    println!("Result = {result}");
    //endregion

    Ok(())
}
