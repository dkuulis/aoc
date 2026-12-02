use anyhow::*;
use std::fs::File;
use std::{io};
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "02";
const SAMPLE_FILE_A: &str = concatcp!("samples/", DAY, "a.txt");
const SAMPLE_FILE_B: &str = concatcp!("samples/", DAY, "b.txt");
const SAMPLE_FILE_C: &str = concatcp!("samples/", DAY, "c.txt");
const SAMPLE_FILE_D: &str = concatcp!("samples/", DAY, "d.txt");

const SAMPLE_FILE_E: &str = concatcp!("samples/", DAY, "e.txt");
const SAMPLE_FILE_F: &str = concatcp!("samples/", DAY, "f.txt");
const SAMPLE_FILE_G: &str = concatcp!("samples/", DAY, "g.txt");
const SAMPLE_FILE_H: &str = concatcp!("samples/", DAY, "h.txt");

const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const SEQ: &str = "roygbv";
const CYCLE_LEN: usize = SEQ.len();

fn decode(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected waypoint: {c}"),
    }
}

fn parse_waypoints<R: BufRead>(reader: R) -> Result<Vec<usize>> {
    let waypoints = io::read_to_string(reader)?;
    Ok(waypoints.trim().chars().map(decode).collect())
}

fn advance(position: usize, waypoint: usize) -> usize {
    let repeat = position / CYCLE_LEN;
    let wrap = usize::from(position % CYCLE_LEN >= waypoint);
    (repeat + wrap) * CYCLE_LEN + waypoint
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        Ok(parse_waypoints(reader)?.into_iter().fold(0, advance))
    }

    for (path, expected) in [
        (SAMPLE_FILE_A, 11),
        (SAMPLE_FILE_B, 30),
        (SAMPLE_FILE_C, 35),
        (SAMPLE_FILE_D, 16),
    ] {
        let actual = part1(BufReader::new(File::open(path)?))?;
        assert_eq!(expected, actual, "sample: {path}");
    }

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let indices = parse_waypoints(reader)?;
        let mut counts = [0usize; CYCLE_LEN];
        indices.into_iter().for_each(|i| counts[i] += 1);

        let position = [0, 5, 4, 3, 2, 1]
            .into_iter()
            .fold(0usize, |position, waypoint| {
                let count = counts[waypoint];
                if count == 0 {
                    return position;
                }

                advance(position, waypoint) + (count - 1) * CYCLE_LEN
            });

        Ok(position)
    }

    for (path, expected) in [
        (SAMPLE_FILE_E, 32),
        (SAMPLE_FILE_F, 33),
        (SAMPLE_FILE_G, 55),
        (SAMPLE_FILE_H, 103),
    ] {
        let actual = part2(BufReader::new(File::open(path)?))?;
        assert_eq!(expected, actual, "sample: {path}");
    }

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
