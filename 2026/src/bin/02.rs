use std::collections::HashMap;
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

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let decode = SEQ.chars().enumerate().map(|e| (e.1, e.0)).collect::<HashMap<_, _>>();

        let waypoints = io::read_to_string(reader)?;
        let indices = waypoints.chars().map(|c| decode[&c]);

        let end = indices.fold(0, |position, waypoint| {
            let letter = position % 6;
            let repeat = position / 6;
            let delta = usize::from(letter >= waypoint);
            let result = (repeat + delta) * 6 + waypoint;

            result
        });

        Ok(end)
    }

    assert_eq!(11, part1(BufReader::new(File::open(SAMPLE_FILE_A)?))?);
    assert_eq!(30, part1(BufReader::new(File::open(SAMPLE_FILE_B)?))?);
    assert_eq!(35, part1(BufReader::new(File::open(SAMPLE_FILE_C)?))?);
    assert_eq!(16, part1(BufReader::new(File::open(SAMPLE_FILE_D)?))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let decode = SEQ.chars().enumerate().map(|e| (e.1, e.0)).collect::<HashMap<_, _>>();

        let waypoints = io::read_to_string(reader)?;
        let indices = waypoints.chars().map(|c| decode[&c]);

        let mut counts = [0usize;6];
        indices.for_each(|i| counts[i] += 1);

        let position = [0, 5, 4, 3, 2, 1]
            .into_iter()
            .fold(0usize, |position, waypoint| {
                let count = counts[waypoint];
                if count == 0 {
                    return position;
                }

                let letter = position % 6;
                let repeat = position / 6;
                let delta = usize::from(letter >= waypoint);

                (repeat + delta + count - 1) * 6 + waypoint
            });

        Ok(position)
    }

    assert_eq!(32, part2(BufReader::new(File::open(SAMPLE_FILE_E)?))?);
    assert_eq!(33, part2(BufReader::new(File::open(SAMPLE_FILE_F)?))?);
    assert_eq!(55, part2(BufReader::new(File::open(SAMPLE_FILE_G)?))?);
    assert_eq!(103, part2(BufReader::new(File::open(SAMPLE_FILE_H)?))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
