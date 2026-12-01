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

fn count_ids<R: BufRead>(reader: R) -> Counter<i32> {
    let lines = reader.lines().flatten();
    let ids = lines.map(|s| s.parse::<i32>().unwrap());
    let counts = ids.collect::<Counter<_>>();

    counts
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<i32> {
        let counts = count_ids(reader);
        let top = counts.k_most_common_ordered(3);
        let answer = top[0].0 * top[1].0 * top[2].0;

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
        let counts = count_ids(reader);
        let top = counts.most_common_ordered();
        let bottom = top.into_iter().rev().take(3).collect::<Vec<_>>();
        let answer = bottom[0].0 * bottom[1].0 * bottom[2].0;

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
