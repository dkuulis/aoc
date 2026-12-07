use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashMap;

const DAY: &str = "07";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Point = (i32, i32);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Rule<'a> {
    Absolute(Point),
    Relative{ p: &'a str, dist: Point},
    Between{ p1: &'a str, p2: &'a str },
}

type Rules<'a> = HashMap<&'a str, Rule<'a>>;

type Coordinates<'a> = HashMap<&'a str, Point>;

fn parse(lines: &[String]) -> Result<Rules<'_>> {
    let mut result = Rules::new();

    for (i, line) in lines.iter().enumerate() {
        let (id, definition) = line
            .split_once(" is ")
            .with_context(|| format!("expected '<id> is <def> on line {}", i + 1))?;

        let rule =
            if let Some(pair) = definition.strip_prefix("at ") {
                let (x,y) = pair.split_once(",").unwrap();
                Rule::Absolute((x.parse()?, y.parse()?))
            } else if let Some(parts) = definition.strip_prefix("between ") {
                let (a, b) = parts.split_once(" and ").unwrap();
                Rule::Between{ p1: a, p2: b }
            } else {
                let (point, from) = definition.split_once(" from ").unwrap();
                let (x,y) = point.split_once(",").unwrap();
                Rule::Relative{p: from, dist: (x.parse()?, y.parse()?)}
            };

        result.insert(id, rule);
    }

    Ok(result)
}

fn find<'a>(what: &'a str, rules: &Rules<'a>, coordinates: &mut Coordinates<'a>) -> Result<Point> {

    if coordinates.contains_key(what) {
        return Ok(coordinates[what]);
    }

    let rule = rules.get(what).with_context(|| format!("{what} not found"))?;

    let position = match rule {
        Rule::Absolute(p) => p,
        Rule::Relative { p, dist } => {
            let base = find(p, rules, coordinates)?;
            &(base.0 + dist.0, base.1 + dist.1)
        },
        Rule::Between { p1, p2 } => {
            let base1 = find(p1, rules, coordinates)?;
            let base2 = find(p2, rules, coordinates)?;
            &((base1.0 + base2.0)/2, (base1.1 + base2.1)/2)
        }
    };

    coordinates.insert(what, *position);
    Ok(*position)
}
fn part1(rules: &Rules<'_>, what: &str) -> Result<Point> {
    let mut coordinates = Coordinates::new();
    find(what, rules, &mut coordinates)
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample, "SHOVEL")?;
    assert_eq!((10185,13797), actual, "sample");

    let (x, y) = time_snippet!(part1(&input, "SHOVEL")?);
    println!("Result = {x},{y}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let (x, y) = time_snippet!(part1(&input, "X")?);
    println!("Result = {x},{y}");
    //endregion

    Ok(())
}
