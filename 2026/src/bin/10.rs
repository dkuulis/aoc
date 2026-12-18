use adv_code_2026::{read_lines, start_day};
use anyhow::Result;
use const_format::concatcp;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::path::Path;

const DAY: &str = "10";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(filename: impl AsRef<Path>) -> Result<Vec<Vec<Vec<u8>>>> {
    let lines = read_lines(filename)?;

    Ok(lines
        .split(|line| line.is_empty())
        .filter(|group| !group.is_empty())
        .map(|group| group.iter().map(|line| line.as_bytes().to_vec()).collect())
        .collect())
}

fn _print(map: &[Vec<u8>]) {
    for row in map {
        for &c in row {
            print!("{}", c as char);
        }
        println!();
    }
}

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn neighbor(map: &[Vec<u8>], y: usize, x: usize, dy: isize, dx: isize) -> Option<(usize, usize)> {
    let ny = y.checked_add_signed(dy)?;
    let nx = x.checked_add_signed(dx)?;
    match map.get(ny)?.get(nx)? {
        b'.' | b'S' | b'@' => Some((ny, nx)),
        _ => None,
    }
}

fn distances(map: &[Vec<u8>]) -> Vec<Vec<usize>> {
    let mut distances: Vec<Vec<usize>> =
        map.iter().map(|row| vec![usize::MAX; row.len()]).collect();
    let mut queue = VecDeque::new();
    for (y, row) in map.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == b'S' {
                distances[y][x] = 0;
                queue.push_back((y, x));
            }
        }
    }

    // Multi-source BFS gives every reachable cell its distance to the nearest S.
    while let Some((y, x)) = queue.pop_front() {
        for (dy, dx) in DIRECTIONS {
            if let Some((ny, nx)) = neighbor(map, y, x, dy, dx) {
                if distances[ny][nx] == usize::MAX {
                    distances[ny][nx] = distances[y][x] + 1;
                    queue.push_back((ny, nx));
                }
            }
        }
    }

    distances
}

fn part1(map: &[Vec<u8>]) -> usize {
    let distances = distances(map);
    map.iter()
        .zip(&distances)
        .flat_map(|(row, distances)| row.iter().zip(distances))
        .filter(|&(&cell, &distance)| cell == b'@' && distance != usize::MAX)
        .map(|(_, &distance)| distance)
        .sum()
}

fn part2(map: &[Vec<u8>]) -> usize {
    let distances = distances(map);

    let mut target = Vec::new();
    let mut start = Vec::new();
    for (y, row) in map.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            match cell {
                b'S' => target.push((y, x)),
                b'@' => start.push((y, x)),
                _ => {}
            }
        }
    }

    // Each robot stays in its own room. Match its target by following distances
    // downhill, so vector indices identify rooms regardless of map scan order.
    let target: Vec<_> = start
        .iter()
        .map(|&position| {
            let (mut y, mut x) = position;
            while distances[y][x] > 0 {
                (y, x) = DIRECTIONS
                    .iter()
                    .filter_map(|&(dy, dx)| neighbor(map, y, x, dy, dx))
                    .find(|&(ny, nx)| distances[ny][nx] < distances[y][x])
                    .expect("a reachable cell has a step toward its target");
            }
            (y, x)
        })
        .collect();

    let heuristic = |state: &[(usize, usize)]| {
        state
            .iter()
            .map(|&(y, x)| distances[y][x])
            .max()
            .unwrap_or(0)
    };
    let h = heuristic(&start);
    let mut frontier = BinaryHeap::from([Reverse((h, h, 0, start.clone()))]);
    let mut best = HashMap::from([(start, 0)]);

    while let Some(Reverse((_, _, moves, state))) = frontier.pop() {
        // Skip outdated entries when a shorter route to this state was found.
        if best.get(&state) != Some(&moves) {
            continue;
        }
        
        // Finished
        if state == target {
            return moves;
        }

        for (dy, dx) in DIRECTIONS {
            // A blocked robot stays put while the others take the same step.
            let next: Vec<_> = state
                .iter()
                .map(|&(y, x)| neighbor(map, y, x, dy, dx).unwrap_or((y, x)))
                .collect();
            let next_moves = moves + 1;
            if best.get(&next).is_some_and(|&known| known <= next_moves) {
                continue;
            }
            let h = heuristic(&next);
            best.insert(next.clone(), next_moves);
            frontier.push(Reverse((next_moves + h, h, next_moves, next)));
        }
    }

    panic!("no sequence of moves puts all robots on the targets")
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = parse(SAMPLE_FILE)?;
    let input = parse(INPUT_FILE)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual: usize = sample.iter().map(|maze| part1(maze)).product();
    assert_eq!(48384, actual);

    let result: usize = input.iter().map(|maze| part1(maze)).product();
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let actual: usize = sample.iter().map(|maze| part2(maze)).product();
    assert_eq!(11424, actual);

    let result: usize = input.iter().map(|maze| part2(maze)).product();
    println!("Result = {result}");
    //endregion

    Ok(())
}
