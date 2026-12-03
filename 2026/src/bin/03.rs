use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader};

const DAY: &str = "03";
const SAMPLE_FILE1: &str = concatcp!("samples/", DAY, "a.txt");
const SAMPLE_FILE2: &str = concatcp!("samples/", DAY, "b.txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Forest = Vec<Vec<bool>>;

fn parse(reader: impl BufRead) -> Result<Vec<Forest>> {
    let lines = reader.lines().collect::<io::Result<Vec<_>>>()?;

    Ok(lines
        .split(|line| line.is_empty())
        .filter(|group| !group.is_empty())
        .map(|group| {
            group
                .iter()
                .map(|line| line.bytes().map(|b| b == b'#').collect())
                .collect()
        })
        .collect())
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1(forest: &[Vec<bool>]) -> usize {
        let size = forest.len();
        let mut result = 0usize;

        for y in 0..size {
            for x in 0..size {
                if !forest[y][x] {
                    continue;
                }
                let limit = (size - y).min(size - x);
                for side in 1..limit {
                    if forest[y][x + side] && forest[y + side][x] && forest[y + side][x + side] {
                        result += 1;
                    }
                }
            }
        }

        result
    }

    let sample = parse(BufReader::new(File::open(SAMPLE_FILE1)?))?;
    let expected = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
    assert_eq!(sample.len(), expected.len(), "part 1 sample count");
    for (i, (forest, expected)) in sample.into_iter().zip(expected).enumerate() {
        let actual = part1(&forest);
        assert_eq!(expected, actual, "sample: {i}");
    }

    let input = parse(BufReader::new(File::open(INPUT_FILE)?))?;
    for forest in &input {
        let result = time_snippet!(part1(forest));
        println!("Result = {result}");
    }
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2(forest: &[Vec<bool>]) -> usize {
        let size = forest.len();
        let mut result = 0usize;

        for y in 0..size {
            for x in 0..size {
                if !forest[y][x] {
                    continue;
                }
                let limit1 = (size - y).min(size - x);
                for side1 in 1..limit1 {
                    let limit2 = (size - y - side1).min(x + 1);
                    for side2 in 0..limit2 {
                        if forest[y + side2][x + side1]
                            && forest[y + side1][x - side2]
                            && forest[y + side1 + side2][x + side1 - side2]
                        {
                            result += 1;
                        }
                    }
                }
            }
        }

        result
    }

    let sample = parse(BufReader::new(File::open(SAMPLE_FILE2)?))?;
    let expected = [1, 1, 1, 1, 6, 6, 5, 196];
    assert_eq!(sample.len(), expected.len(), "part 2 sample count");
    for (i, (forest, expected)) in sample.into_iter().zip(expected).enumerate() {
        let actual = part2(&forest);
        assert_eq!(expected, actual, "sample: {i}");
    }

    for forest in &input {
        let result = time_snippet!(part2(forest));
        println!("Result = {result}");
    }
    //endregion

    Ok(())
}
