use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{hash_map::Entry, HashMap, HashSet, VecDeque};

const DAY: &str = "06";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Connections = HashMap<i32, HashSet<i32>>;

fn parse(lines: &[String]) -> Result<Connections> {
    let mut result = Connections::new();

    for (i, line) in lines.iter().enumerate() {
        let (from, targets) = line
            .split_once('-')
            .with_context(|| format!("expected 'id-neighbours' on line {i}"))?;

        let from = from.parse::<i32>()?;
        for part in targets.split(',') {
            let to = part.parse::<i32>()?;

            result.entry(from).or_default().insert(to);
            result.entry(to).or_default().insert(from);
        }
    }

    Ok(result)
}

fn part1(data: &Connections) -> Result<i32> {
    let mut remaining = data.clone();

    loop {
        ensure!(!remaining.is_empty(), "no IDs remain after reduction");

        if remaining.len() == 1 {
            return Ok(*remaining.keys().next().unwrap());
        }

        let border: HashSet<_> = remaining
            .iter()
            .filter_map(|(&id, neighbors)| (neighbors.len() < 4).then_some(id))
            .collect();

        ensure!(!border.is_empty(), "reduction stalled");

        remaining.retain(|id, neighbors| {
            if border.contains(id) {
                return false;
            }
            neighbors.retain(|neighbor| !border.contains(neighbor));
            true
        });
    }
}

type Point = (i32, i32);

fn distances(data: &Connections, start: i32) -> HashMap<i32, i32> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(id) = queue.pop_front() {
        let distance = distances[&id] + 1;
        for &neighbor in &data[&id] {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn locate(data: &Connections, anchors: [(i32, Point); 3], target: i32) -> Result<Point> {
    let corners: Vec<_> = data
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
        .collect();

    let a = corners[0];
    let da = distances(data, a);

    let b = corners
        .into_iter()
        .filter(|&id| id != a)
        .min_by_key(|id| da[id])
        .context("no adjacent corner found")?;
    let side = da[&b];
    let db = distances(data, b);

    let grid: HashMap<_, _> = data
        .keys()
        .map(|&id| {
            let x = (da[&id] - db[&id] + side) / 2;
            (id, (x, da[&id] - x))
        })
        .collect();

    for swap in [false, true] {
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let transform = |(x, y): Point| {
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    (sx * x, sy * y)
                };
                let (id, (anchor_x, anchor_y)) = anchors[0];
                let (x, y) = transform(grid[&id]);
                let offset = (anchor_x - x, anchor_y - y);
                let position = |id| {
                    let (x, y) = transform(grid[&id]);
                    (x + offset.0, y + offset.1)
                };

                if anchors.iter().all(|&(id, point)| position(id) == point) {
                    return Ok(position(target));
                }
            }
        }
    }

    bail!("no orientation matches the anchor coordinates")
}

fn part2(data: &Connections) -> Result<Point> {
    locate(data, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample)?;
    assert_eq!(6, actual, "sample");

    let result = time_snippet!(part1(&input)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let actual = locate(&sample, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)?;
    assert_eq!((12, 22), actual, "sample");

    let (x, y) = time_snippet!(part2(&input)?);
    println!("Result = {x},{y}");
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locates_light_in_every_orientation() -> Result<()> {
        let lines = include_str!("../../samples/06.txt")
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let data = parse(&lines)?;

        for swap in [false, true] {
            for sx in [-1, 1] {
                for sy in [-1, 1] {
                    let orient = |(x, y): Point| {
                        let (x, y) = if swap { (y, x) } else { (x, y) };
                        (sx * x + 17, sy * y - 9)
                    };
                    let anchors = [
                        (1, orient((0, 1))),
                        (2, orient((2, 0))),
                        (3, orient((0, 2))),
                    ];
                    assert_eq!(locate(&data, anchors, 7)?, orient((2, 2)));
                }
            }
        }

        Ok(())
    }
}
