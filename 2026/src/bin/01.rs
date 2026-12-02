use anyhow::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "01";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn top((id1, count1): (i32, usize), (id2, count2): (i32, usize)) -> bool {
    count1 > count2 || (count1 == count2 && id1 < id2)
}

fn bottom((id1, count1): (i32, usize), (id2, count2): (i32, usize)) -> bool {
    count1 < count2 || (count1 == count2 && id1 < id2)
}

fn select_ids<R, F>(reader: R, k: usize, ordering: F) -> Result<Vec<(i32, usize)>>
where
    R: BufRead,
    F: Fn((i32, usize), (i32, usize)) -> bool,
{
    let mut counts = HashMap::<i32, usize>::new();
    for line in reader.lines() {
        let id = line?.parse::<i32>()?;
        *counts.entry(id).or_default() += 1;
    }

    ensure!(counts.len() >= k, "expected at least {k} distinct IDs");

    let mut top = Vec::with_capacity(k);
    for entry in counts {
        let slot = top.iter().position(|&entry2| ordering(entry, entry2)).unwrap_or(top.len());
        if slot < k {
            if top.len() == k {
                top.pop();
            }
            top.insert(slot, entry);
        }
    }

    Ok(top)
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<i32> {
        Ok(select_ids(reader, 3, top)?.into_iter().map(|(id, _)| id).product())
    }

    let sample_file = BufReader::new(File::open(SAMPLE_FILE)?);
    let sample = part1(sample_file)?;
    assert_eq!(186276, sample);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<i32> {
        Ok(select_ids(reader, 3, bottom)?.into_iter().map(|(id, _)| id).product())
    }

    let sample_file = BufReader::new(File::open(SAMPLE_FILE)?);
    let sample = part2(sample_file)?;
    assert_eq!(193050, sample);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
