use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::ops::RangeInclusive;

const DAY: &str = "11";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

struct Instruction {
    operation: Operation,
    condition: Condition,
}

enum Operation {
    Addition(i64),
    Reduction(i64),
}

enum Condition {
    Always,
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Debug, Default, PartialEq, Eq)]
struct RangeSet {
    // Sorted by start; ranges never overlap or touch (insertion merges them).
    ranges: Vec<RangeInclusive<i64>>,
}

impl RangeSet {
    // Keep ranges sorted, disjoint, and separated by at least one missing value.
    fn insert(&mut self, range: RangeInclusive<i64>) {
        if range.is_empty() {
            return;
        }

        let (mut start, mut end) = range.into_inner();

        // Skip ranges strictly before the new range, leaving a gap between them.
        // Adding one includes adjacency; saturation avoids overflow at i64::MAX.
        let first = self
            .ranges
            .partition_point(|range| range.end().saturating_add(1) < start);

        let mut last = first;
        // Absorb overlapping or adjacent ranges, extending the bounds as we go.
        // An extended end may reach further ranges that must also be merged.
        while last < self.ranges.len() && *self.ranges[last].start() <= end.saturating_add(1) {
            start = start.min(*self.ranges[last].start());
            end = end.max(*self.ranges[last].end());
            last += 1;
        }

        // Replace the absorbed ranges, or insert at `first` if none were absorbed.
        self.ranges.splice(first..last, [start..=end]);
    }

    fn len(&self) -> u128 {
        self.ranges
            .iter()
            .map(|range| (i128::from(*range.end()) - i128::from(*range.start()) + 1) as u128)
            .sum()
    }
}

fn parse_line(input: &str) -> Result<Instruction> {
    let command = input.strip_prefix("acc = ").expect(" missing acc command");

    let (operation, condition) = command.split_once(" if acc ").unwrap_or((command, "="));

    let operation = if let Some(a) = operation.strip_prefix("acc + ") {
        Operation::Addition(a.parse()?)
    } else if let Some(a) = operation.strip_suffix(" - acc") {
        Operation::Reduction(a.parse()?)
    } else {
        unreachable!();
    };

    let condition = if let Some(a) = condition.strip_prefix("> ") {
        Condition::GreaterThan(a.parse()?)
    } else if let Some(a) = condition.strip_prefix("< ") {
        Condition::LessThan(a.parse()?)
    } else {
        Condition::Always
    };

    Ok(Instruction { operation, condition })
}

fn execute(instructions: &[Instruction], init: i64) -> i64 {
    let mut acc = init;

    for i in instructions {
        let skip = match i.condition {
            Condition::Always => false,
            Condition::GreaterThan(value) => acc <= value,
            Condition::LessThan(value) => acc >= value,
        };
        if skip {
            continue;
        }
        acc = match i.operation {
            Operation::Addition(value) => acc + value,
            Operation::Reduction(value) => value - acc,
        };
    }

    acc
}

fn backwards(instructions: &[Instruction], init: RangeInclusive<i64>) -> RangeSet {
    let mut results = RangeSet::default();
    results.insert(init);

    for i in instructions.iter().rev() {
        let mut updated = RangeSet::default();
        for acc in results.ranges {
            let (start, end) = acc.into_inner();

            // Wider bounds let us clip inverse operations to the i64 domain.
            let (mut previous_start, mut previous_end) = match i.operation {
                Operation::Addition(value) => (
                    i128::from(start) - i128::from(value),
                    i128::from(end) - i128::from(value),
                ),
                Operation::Reduction(value) => (
                    i128::from(value) - i128::from(end),
                    i128::from(value) - i128::from(start),
                ),
            };

            // The condition is evaluated BEFORE the operation. In reverse there
            // are two possible paths: it ran (use the inverse bounds above), or
            // it was skipped (the accumulator stayed within start..=end).
            match i.condition {
                // Unconditional instructions only have the path where they ran.
                Condition::Always => {}
                Condition::GreaterThan(value) => {
                    // Ran: keep inverse values > value; inclusive bounds need +1.
                    previous_start = previous_start.max(i128::from(value) + 1);
                    // Skipped: keep unchanged values <= value.
                    updated.insert(start..=end.min(value));
                }
                Condition::LessThan(value) => {
                    // Ran: keep inverse values < value; inclusive bounds need -1.
                    previous_end = previous_end.min(i128::from(value) - 1);
                    // Skipped: keep unchanged values >= value.
                    updated.insert(start.max(value)..=end);
                }
            }

            // Add the path where the instruction ran, after clipping to i64.
            // Either path may be empty; insertion merges any overlap between them.
            previous_start = previous_start.max(i128::from(i64::MIN));
            previous_end = previous_end.min(i128::from(i64::MAX));
            if previous_start <= previous_end {
                updated.insert(previous_start as i64..=previous_end as i64);
            }
        }

        results = updated;
    }

    results
}

fn parse(data: &[String]) -> Result<Vec<Instruction>> {
    data.iter().map(|line| parse_line(line)).collect()
}

fn part1(instructions: &[Instruction]) -> i64 {
    execute(instructions, 2026)
}

fn part2(instructions: &[Instruction]) -> u128 {
    backwards(instructions, 2026..=2026).len()
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample);
    assert_eq!(3545, actual, "sample");

    let result = time_snippet!(part1(&input));
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let actual = part2(&sample);
    assert_eq!(40, actual);

    let result = time_snippet!(part2(&input));
    println!("Result = {result}");
    //endregion

    Ok(())
}
