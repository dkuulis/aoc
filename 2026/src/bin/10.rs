use adv_code_2026::{read_lines, start_day};
use anyhow::Result;
use const_format::concatcp;
use std::collections::VecDeque;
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

fn _print(board: &[Vec<u8>]) {
    for row in board {
        for &c in row {
            print!("{}", c as char);
        }
        println!();
    }
}

fn distance(y: usize, x: usize, board: &[Vec<u8>]) -> Option<usize> {
    let mut visited: Vec<Vec<bool>> = board.iter().map(|row| vec![false; row.len()]).collect();
    visited[y][x] = true;
    let mut queue = VecDeque::from([(y, x, 0)]);

    while let Some((y, x, steps)) = queue.pop_front() {
        if board[y][x] == b'S' {
            return Some(steps);
        }

        for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            // Enclosing '#' walls keep queued cells away from the board edges.
            let ny = y.checked_add_signed(dy).unwrap();
            let nx = x.checked_add_signed(dx).unwrap();
            let cell = board[ny][nx];
            if !visited[ny][nx] && matches!(cell, b'.' | b'S') {
                visited[ny][nx] = true;
                queue.push_back((ny, nx, steps + 1));
            }
        }
    }

    None
}

fn part1(board: &[Vec<u8>]) -> usize {
    board
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(x, &c)| {
                    if c == b'@' {
                        distance(y, x, board)
                    } else {
                        None
                    }
                })
                .sum::<usize>()
        })
        .sum::<usize>()
}

fn part2(_board: &[Vec<u8>]) -> usize {
    0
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
    assert_eq!(0, actual);

    let result: usize = input.iter().map(|maze| part2(maze)).product();
    println!("Result = {result}");
    //endregion

    Ok(())
}
