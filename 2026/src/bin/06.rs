use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet};

const DAY: &str = "06";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Connections = HashMap<i32, HashSet<i32>>;

fn parse(lines: &[String]) -> Result<Connections> {
    let mut result = Connections::new();

    for (i, line) in lines.iter().enumerate() {
        let (from, targets) = line
            .split_once('-')
            .with_context(|| format!("expected 'id-neighbours' on line {i}"))?;

        let from = from.parse::<i32>()?;
        for part in targets.split(',') {
            let to = part.parse::<i32>()?;

            result.entry(from).or_default().insert(to);
            result.entry(to).or_default().insert(from);
        }
    }

    Ok(result)
}

fn part1(data: &Connections) -> Result<i32> {
    let mut remaining = data.clone();

    loop {
        ensure!(!remaining.is_empty(), "no IDs remain after reduction");

        if remaining.len() == 1 {
            return Ok(*remaining.keys().next().unwrap());
        }

        let removed: HashSet<_> = remaining
            .iter()
            .filter_map(|(&id, neighbors)| (neighbors.len() < 4).then_some(id))
            .collect();

        ensure!(!removed.is_empty(), "reduction stalled with multiple IDs");

        remaining.retain(|id, neighbors| {
            if removed.contains(id) {
                return false;
            }
            neighbors.retain(|neighbor| !removed.contains(neighbor));
            true
        });
    }
}

fn part2(_: &Connections) -> Result<i32> {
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
    assert_eq!(6, actual, "sample");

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
