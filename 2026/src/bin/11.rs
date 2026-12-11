use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;

const DAY: &str = "11";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

struct Instruction {
    addition: bool,
    argument: i64,
    condition: Condition,
}

enum Condition {
    Always,
    GreaterThan(i64),
    LessThan(i64),
}

fn parse_line(input: &str) -> Result<Instruction> {
    let command = input
        .strip_prefix("acc = ")
        .expect(" missing acc command");

    let (operation, condition) = command.split_once(" if acc ").unwrap_or((command, "="));

    let (addition, argument) = if let Some(a) = operation.strip_prefix("acc + ") {
        (true, a.parse()?)
    } else if let Some(a) = operation.strip_suffix(" - acc") {
        (false, a.parse()?)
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

    Ok(Instruction {
        addition,
        argument,
        condition,
    })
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
        acc = if i.addition {
            acc + i.argument
        } else {
            i.argument - acc
        };
    }

    acc
}

fn parse(data: &[String]) -> Result<Vec<Instruction>> {
    data.iter().map(|line| parse_line(line)).collect()
}

fn part1(instructions: &[Instruction]) -> Result<i64> {
    Ok(execute(instructions, 2026))
}

fn part2(_instructions: &[Instruction]) -> Result<i64> {
    Ok(0)
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample)?;
    assert_eq!(3545, actual, "sample");

    let result = time_snippet!(part1(&input)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let actual = part2(&sample)?;
    assert_eq!(0, actual);

    let result = time_snippet!(part2(&input)?);
    println!("Result = {result}");
    //endregion

    Ok(())
}
