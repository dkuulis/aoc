use counter::Counter;
use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<i32> {
        let lines = reader.lines().flatten().collect::<Vec<_>>();
        let ids = lines.into_iter().map(|s| s.parse::<i32>().unwrap()).collect::<Vec<_>>();
        let counts = ids.into_iter().collect::<Counter<_>>();
        let top = counts.k_most_common_ordered(3);
        let answer = top[0].0 * top[1].0 * top[2].0;
        Ok(answer)
    }

    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<i32> {
        let lines = reader.lines().flatten().collect::<Vec<_>>();
        let ids = lines.into_iter().map(|s| s.parse::<i32>().unwrap()).collect::<Vec<_>>();
        let counts = ids.into_iter().collect::<Counter<_>>();
        let top = counts.most_common_ordered();
        let bottom = top.into_iter().rev().take(3).collect::<Vec<_>>();
        let answer = bottom[0].0 * bottom[1].0 * bottom[2].0;
        Ok(answer)
    }

    assert_eq!(193050, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
