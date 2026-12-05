use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashSet;

const DAY: &str = "05";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Debug, Clone, PartialEq, Eq)]
enum Button<'a> {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { from: &'a str, to: &'a str },
    Oct,
    Bksp,
}

fn parse_button(input: &str) -> Result<Button<'_>> {
    let command = input
        .strip_prefix('[')
        .unwrap()
        .strip_suffix(']')
        .unwrap();

    if command == "oct" {
        Ok(Button::Oct)
    } else if command == "bksp" {
        Ok(Button::Bksp)
    } else if let Some(operand) = command.strip_prefix('*') {
        Ok(Button::Multiply(operand.parse()?))
    } else if let Some(operand) = command.strip_prefix('/') {
        Ok(Button::Divide(operand.parse()?))
    } else if let Some((from, to)) = command.split_once("->") {
        Ok(Button::Replace { from, to })
    } else {
        Ok(Button::Append(command.parse()?))
    }
}

fn parse(data: &str) -> Result<Vec<Button<'_>>> {
    data.split_whitespace().map(parse_button).collect()
}

fn execute(value: i32, button: &Button<'_>) -> Result<i32> {
    Ok(match button {
        Button::Append(o) => value * 10 + o,
        Button::Multiply(o) => value * o,
        Button::Divide(o) => value / o,
        Button::Replace { from, to } => value.to_string().replace(*from, to).parse::<i32>()?,
        Button::Oct => format!("{value:o}").parse::<i32>()?,
        Button::Bksp => value / 10,
    })
}

fn part1(buttons: &[Button<'_>]) -> Result<i32> {
    let mut values = HashSet::from([0]);

    for _ in 0..3 {
        let previous = values.clone();
        for value in previous {
            for button in buttons {
                let next = execute(value, button)?;
                values.insert(next);
            }
        }
    }

    Ok(values.iter().sum())
}

fn part2(buttons: &[Button<'_>]) -> Result<i32> {
    let mut values = HashSet::from([0]);
    let mut pending = vec![0];

    while let Some(value) = pending.pop() {
        for button in buttons {
            let next = execute(value, button)?;
            if next < 10000 && values.insert(next) {
                pending.push(next);
            }
        }
    }

    Ok(values.iter().sum())
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_file(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_file(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample)?;
    assert_eq!(4268, actual, "sample");

    let result = time_snippet!(part1(&input)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let actual = part2(&sample)?;
    assert_eq!(35332647, actual);

    let result = time_snippet!(part2(&input)?);
    println!("Result = {result}");
    //endregion

    Ok(())
}
