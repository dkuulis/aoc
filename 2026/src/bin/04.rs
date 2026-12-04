use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::min;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "04" ;
const SAMPLE_FILE1: &str = concatcp!("samples/", DAY, "a.txt");
const SAMPLE_FILE2: &str = concatcp!("samples/", DAY, "b.txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(reader: impl BufRead) -> Result<Vec<String>> {
    let lines = reader
        .lines()
        .enumerate()
        .map(|(i, line)| line.with_context(|| format!("failed to read line {}", i + 1)))
        .collect::<Result<Vec<_>>>()?;

    Ok(lines)
}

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

fn find_cycle(data: &String) -> usize {
    let limit = data.len();
    let chars = data.chars().collect::<Vec<_>>();

    for size in 1..limit {
        if check(&chars, size) {
            return size;
        }
    }
    limit // no repeats...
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
