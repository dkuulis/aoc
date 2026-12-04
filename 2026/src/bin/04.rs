use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::min;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "04" ;
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(reader: impl BufRead) -> Result<Vec<String>> {
    let lines = reader
        .lines()
        .enumerate()
        .map(|(i, line)| line.with_context(|| format!("failed to read line {}", i + 1)))
        .collect::<Result<Vec<_>>>()?;

    Ok(lines)
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = parse(BufReader::new(File::open(SAMPLE_FILE)?))?;
    let input = parse(BufReader::new(File::open(INPUT_FILE)?))?;

    //region Part 1
    println!("=== Part 1 ===");

    fn check(chars: &Vec<char>, size: usize) -> bool {
        let limit = chars.len();

        for i in 0..size { // check character repeats
            let mut c = '?'; // repeat character, initially unknown
            let mut p = i;
            while p < limit { // check each repeat
                let t = chars[p]; // test char
                if c != '?' && t != '?' && c != t {
                    return false;
                }
                if c == '?' {
                    c = t;
                }
                p += size;
            }
        }

        true
    }

    fn part1(data: &String) -> usize {
        let limit = data.len();
        let chars = data.chars().collect::<Vec<_>>();

        for size in 1..limit {
            if check(&chars, size) {
                return size;
            }
        }
        limit // no repeats...
    }

    let expected = [3, 2, 5, 4, 1, 1];
    assert_eq!(sample.len(), expected.len(), "part 1 sample count");
    for (i, (data, expected)) in sample.iter().zip(expected).enumerate() {
        let actual = part1(data);
        assert_eq!(expected, actual, "sample: {i}");
    }

    let result = time_snippet!(input.iter().map(|data| part1(data)).sum::<usize>());
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2(data: &String) -> usize {
        0
    }

    let expected = [0usize; 6];
    assert_eq!(sample.len(), expected.len(), "part 2 sample count");
    for (i, (data, expected)) in sample.iter().zip(expected).enumerate() {
        let actual = part2(data);
        assert_eq!(expected, actual, "sample: {i}");
    }

    let result = time_snippet!(input.iter().map(|data| part2(data)).sum::<usize>());
    println!("Result = {result}");
    //endregion

    Ok(())
}
