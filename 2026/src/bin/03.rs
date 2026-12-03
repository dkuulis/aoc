use anyhow::*;
use std::fs::File;
use std::io;
use std::cmp::min;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "03";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn decode(c: char) -> bool {
    c == '#'
}

fn parse<R: BufRead>(reader: R) -> Result<Vec<Vec<Vec<bool>>>> {
    let lines = reader.lines().collect::<io::Result<Vec<_>>>()?;

    Ok(lines
        .split(|line| line.is_empty())
        .filter(|group| !group.is_empty())
        .map(|group| {
            group
                .iter()
                .map(|line| line.chars().map(decode).collect())
                .collect()
        })
        .collect())
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1(forest: Vec<Vec<bool>>) -> Result<usize> {
        let size = forest.len();
        let mut result = 0usize;

        for y in 0..size-1 {
            for x in 0..size-1 {
                if forest[y][x] {
                    let max = min(size - y, size - x);
                    for side in 1..max {
                        if forest[y][x+side] &&
                            forest[y+side][x] &&
                            forest[y+side][x+side]
                        {
                            result += 1;
                        }
                    }
                }
            }
        }
        Ok(result)
    }

    let sample = parse(BufReader::new(File::open(SAMPLE_FILE)?))?;
    for (i, (forest, expected)) in
        sample.into_iter().zip([1, 1, 1, 1, 2, 2, 2, 2, 5, 30].into_iter()).enumerate()
    {
        let actual = part1(forest)?;
        assert_eq!(expected, actual, "sample: {i}");
    }

    let input = parse(BufReader::new(File::open(INPUT_FILE)?))?;
    for forest in input {
        let result = time_snippet!(part1(forest)?);
        println!("Result = {result}");
    }
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2(forest: Vec<Vec<bool>>) -> Result<usize> {
        Ok(0)
    }

    let sample = parse(BufReader::new(File::open(SAMPLE_FILE)?))?;
    for (i, (forest, expected)) in
        sample.into_iter().zip([0; 10].into_iter()).enumerate()
    {
        let actual = part2(forest)?;
        assert_eq!(expected, actual, "sample: {i}");
    }

    let input = parse(BufReader::new(File::open(INPUT_FILE)?))?;
    for forest in input {
        let result = time_snippet!(part2(forest)?);
        println!("Result = {result}");
    }
    //endregion

    Ok(())
}
