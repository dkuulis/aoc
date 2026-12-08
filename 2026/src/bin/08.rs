use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;

const DAY: &str = "08";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(lines: &[String]) -> Result<(&str, u64, u64)> {
    let seed = lines[0].strip_prefix("Seed: ").unwrap();
    let start = lines[1].strip_prefix("Password start: ").unwrap().parse::<u64>()? - 1;
    let length = lines[2].strip_prefix("Password length: ").unwrap().parse::<u64>()?;

    Ok((seed, start, length))
}

fn find(buffer: &[u8], mut i: u64) -> u8 {
    // All positions are 0-based; steps n start at 1. For seed length size,
    // the length after step n is L_n = size + n*(n+1)/2.
    // For d = i - size, step n satisfies n*(n-1)/2 <= d < n*(n+1)/2,
    // giving n = floor((1 + sqrt(8*d + 1))/2).
    // Step n appends source indices n-1..=2*n-2 in reverse order.
    // Offset k = i - L_(n-1) = i - size - n*(n-1)/2 therefore copies
    // index j = 2*n - 2 - k = n*(n+3)/2 - 2 - d.
    // Thus f(i) = f(j) until i < size, where f(i) = buffer[i].
    let size = u64::try_from(buffer.len()).unwrap();

    while i >= size {
        let d = i - size;
        let n = (8 * d + 1).isqrt().div_ceil(2);
        i = n * (n + 3) / 2 - 2 - d;
    }

    let index = usize::try_from(i).unwrap();
    buffer[index]
}

fn solve(seed: &str, start: u64, length: u64) -> Result<String> {
    let total = start + length;
    let buffer = seed.as_bytes();

    let password = (start..total)
        .map(|i| find(buffer, i))
        .collect::<Vec<_>>();

    Ok(String::from_utf8(password)?)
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

    let extra = 100_000_000_000_000u64;

    let actual = solve(sample.0, sample.1 + extra, sample.2)?;
    assert_eq!("edebcaac", actual);

    let result = time_snippet!(solve(input.0, input.1 + extra, input.2)?);
    println!("Result = {result}");
    //endregion

    Ok(())
}
