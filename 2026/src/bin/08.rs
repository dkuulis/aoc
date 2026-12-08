use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;

const DAY: &str = "08";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(lines: &[String]) -> Result<(&str, usize, usize)> {
    let seed = lines[0].strip_prefix("Seed: ").unwrap();
    let start = lines[1].strip_prefix("Password start: ").unwrap().parse::<i32>()? - 1;
    let length = lines[2].strip_prefix("Password length: ").unwrap().parse()?;

    Ok((seed, start as usize, length))
}

fn solve(seed: &str, start: usize, length: usize) -> Result<String> {
    let total = start + length;
    let mut buffer: Vec<u8> = seed.as_bytes().to_vec();
    buffer.reserve(total);

    let mut i = 0usize;
    while buffer.len() < total {
        for j in (i..=2 * i).rev() {
            buffer.push(buffer[j]);
        }
        i += 1;
    }

    let password = &buffer[start..total];
    Ok(str::from_utf8(password)?.to_owned())
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = solve(sample.0, sample.1, sample.2)?;
    assert_eq!("dceacbed", actual);

    let result = time_snippet!(solve(input.0, input.1, input.2)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let extra = 100000000000000usize;

    let actual = solve(sample.0, sample.1 + extra, sample.2)?;
    assert_eq!("edebcaac", actual);

    let result = time_snippet!(solve(input.0, input.1 + extra, input.2)?);
    println!("Result = {result}");
    //endregion

    Ok(())
}
