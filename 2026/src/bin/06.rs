use std::collections::{HashMap, HashSet};
use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;

const DAY: &str = "06";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Connections = HashMap<i32, HashSet<i32>>;

fn parse(lines: &[String]) -> Result<Connections> {
    let mut result = HashMap::new();

    lines.iter().for_each(|line| {
        let (from, targets) = line.split_once("-").unwrap();
        let from = from.parse::<i32>().unwrap();

        targets.split(',').for_each(|part| {
            let to = part.parse::<i32>().unwrap();

            result.entry(from).or_insert_with(HashSet::new).insert(to);
            result.entry(to).or_insert_with(HashSet::new).insert(from);
        });
    });

    Ok(result)
}

fn part1(data: &Connections) -> Result<i32> {
    if data.len() == 1 {
        return Ok(data.keys().next().unwrap().clone());
    }

    let mut reduced = HashMap::new();
    let mut removed = HashSet::new();

    for (key, list) in data.iter() {
        if list.len() < 4 {
            removed.insert(key.clone());
        }
    }

    for (key, list) in data.iter() {
        if list.len() >= 4 {
            let remaining = list.difference(&removed).cloned().collect::<HashSet<_>>();
            reduced.insert(key.clone(), remaining);
        }
    }

    part1(&reduced)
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
