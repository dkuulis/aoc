use anyhow::{Context, Result};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn start_day(day: &str) {
    println!("Advent of Code 2026 - Day {:0>2}", day);
}

pub fn parse_lines(filename: impl AsRef<Path>) -> Result<Vec<String>> {
    BufReader::new(File::open(filename)?)
        .lines()
        .enumerate()
        .map(|(i, line)| line.with_context(|| format!("failed to read line {}", i + 1)))
        .collect()
}

