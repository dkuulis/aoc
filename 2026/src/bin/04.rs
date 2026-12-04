use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "04";
const SAMPLE_FILE1: &str = concatcp!("samples/", DAY, "a.txt");
const SAMPLE_FILE2: &str = concatcp!("samples/", DAY, "b.txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(reader: impl BufRead) -> Result<Vec<String>> {
    reader
        .lines()
        .enumerate()
        .map(|(i, line)| line.with_context(|| format!("failed to read line {}", i + 1)))
        .collect()
}

fn check_cycle(data: &[u8], size: usize) -> bool {
    // check each group
    (0..size).all(|offset| {
        // iterate over group, dropping '?'
        let mut group = data[offset..]
            .iter()
            .step_by(size)
            .filter(|&&ch| ch != b'?');

        // match first with the rest of group
        match group.next() {
            Some(first) => group.all(|ch| ch == first),
            None => true, // empty group - was just '?'s
        }
    })
}

fn find_cycle(data: &str) -> usize {
    let bytes = data.as_bytes();

    (1..bytes.len())
        .find(|&size| check_cycle(bytes, size))
        .unwrap_or(bytes.len()) // max cycle is len
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample1 = parse(BufReader::new(File::open(SAMPLE_FILE1)?))?;
    let sample2 = parse(BufReader::new(File::open(SAMPLE_FILE2)?))?;
    let input = parse(BufReader::new(File::open(INPUT_FILE)?))?;

    //region Part 1
    println!("=== Part 1 ===");

    let expected = [3, 2, 5, 4, 1, 1];
    assert_eq!(sample1.len(), expected.len(), "part 1 sample count");
    for (i, (data, expected)) in sample1.iter().zip(expected).enumerate() {
        let actual = find_cycle(data);
        assert_eq!(expected, actual, "sample: {i}");
    }

    let result = time_snippet!(input.iter().map(|data| find_cycle(data)).sum::<usize>());
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let sample2 = sample2.join("");
    let actual = find_cycle(&sample2);
    assert_eq!(16, actual);

    let input2 = input.join("");
    let result = time_snippet!(find_cycle(&input2));
    println!("Result = {result}");
    //endregion

    Ok(())
}
