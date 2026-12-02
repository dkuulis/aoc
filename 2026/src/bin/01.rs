use counter::Counter;
use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "01";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn count_ids<R: BufRead>(reader: R) -> Result<Counter<i32>> {
    reader.lines().map(|line| {
        Ok(line?.parse::<i32>()?)
    }).collect()
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<i32> {
        let counts = count_ids(reader)?;
        ensure!(counts.len() >= 3, "expected at least three distinct IDs");
        let answer = counts.most_common_ordered()
            .into_iter()
            .take(3)
            .map(|(id, _)| id)
            .product();

        Ok(answer)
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
        let counts = count_ids(reader)?;
        ensure!(counts.len() >= 3, "expected at least three distinct IDs");
        let answer = counts.most_common_ordered()
            .into_iter()
            .rev()
            .take(3)
            .map(|(id, _)| id)
            .product();

        Ok(answer)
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
