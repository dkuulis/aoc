use adv_code_2026::{read_lines, start_day};
use anyhow::Result;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::VecDeque;
use std::path::Path;

const DAY: &str = "09";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

// Tile connections in above, left, below, right order.
const TILE_PATTERNS: [(u8, [i8; 4]); 7] = [
    (b'#', [-1, -1, -1, -1]),
    (b'|', [1, -1, 1, -1]),
    (b'-', [-1, 1, -1, 1]),
    (b'F', [-1, -1, 1, 1]),
    (b'7', [-1, 1, 1, -1]),
    (b'L', [1, -1, -1, 1]),
    (b'J', [1, 1, -1, -1]),
];

// Coordinates of the four edges in a Vec<Vec<[i8; 2]>> connection grid.
fn neighbours(y: usize, x: usize) -> [(usize, usize, usize); 4] {
    [
        (y, x, 0),     // above
        (y, x, 1),     // left
        (y + 1, x, 0), // below
        (y, x + 1, 1), // right
    ]
}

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

fn cost(board: &[Vec<u8>]) -> usize {
    let mut cost = 0;

    for (y, row) in board.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            cost += match c {
                b'.' | b'#' => 0,
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => unreachable!(),
            } * (1 + y + x * 1000);
        }
    }

    cost
}

fn connections(board: &[Vec<u8>]) -> Vec<Vec<[i8; 2]>> {
    let size = board.len();

    // store above [0] and left [1] connections for cell y,x
    // connections are symmetric and commutative
    // see the cells below and to the right for those connections
    let mut connections = vec![vec![[0_i8; 2]; size + 1]; size + 1];

    // mark no connections outside
    for i in 0..=size {
        connections[i][0][1] = -1;
        connections[i][size][1] = -1;
        connections[0][i][0] = -1;
        connections[size][i][0] = -1;
    }

    // mark known data from board
    for (y, row) in board.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == b'.' {
                continue;
            }
            let &(_, pattern) = TILE_PATTERNS
                .iter()
                .find(|&(tile, _)| *tile == c)
                .expect("unknown tile");
            for ((y, x, direction), value) in neighbours(y, x).into_iter().zip(pattern) {
                connections[y][x][direction] = value;
            }
        }
    }

    connections
}

fn propagate(connections: &mut [Vec<[i8; 2]>]) {
    let size = connections.len() - 1;

    let mut queue: VecDeque<_> = (0..size)
        .flat_map(|y| (0..size).map(move |x| (y, x)))
        .collect();
    let mut queued = vec![vec![true; size]; size];
    let offsets = [(-1, 0), (0, -1), (1, 0), (0, 1)];

    while let Some((y, x)) = queue.pop_front() {
        queued[y][x] = false;
        let neighbours = neighbours(y, x);
        let values = neighbours.map(|(y, x, direction)| connections[y][x][direction]);
        let blocked = values.iter().filter(|&&c| c < 0).count();
        let connected = values.iter().filter(|&&c| c > 0).count();

        // Three blocked sides or two connections block the remaining sides.
        // Two blocked sides require connections on the remaining sides.
        let replacement = if blocked == 3 || connected == 2 {
            Some(-1)
        } else if blocked == 2 {
            Some(1)
        } else {
            None
        };

        if let Some(value) = replacement {
            for (((edge_y, edge_x, direction), current), (dy, dx)) in
                neighbours.into_iter().zip(values).zip(offsets)
            {
                if current != 0 {
                    continue;
                }
                connections[edge_y][edge_x][direction] = value;

                // Only the cell across the changed edge needs to be revisited.
                // Boundary edges are blocked, so an unknown edge is always internal.
                let next_y = y.checked_add_signed(dy).unwrap();
                let next_x = x.checked_add_signed(dx).unwrap();
                if !queued[next_y][next_x] {
                    queued[next_y][next_x] = true;
                    queue.push_back((next_y, next_x));
                }
            }
        }
    }
}

fn reconstruct(connections: &[Vec<[i8; 2]>]) -> Vec<Vec<u8>> {
    let size = connections.len() - 1;

    (0..size)
        .map(|y| {
            (0..size)
                .map(|x| {
                    let pattern =
                        neighbours(y, x).map(|(y, x, direction)| connections[y][x][direction]);

                    if pattern.contains(&0) {
                        return b'.';
                    }

                    TILE_PATTERNS
                        .iter()
                        .find(|&(_, candidate)| *candidate == pattern)
                        .expect("invalid connection pattern")
                        .0
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}

fn assert_square(board: &[Vec<u8>]) {
    assert!(
        board.iter().all(|row| row.len() == board.len()),
        "expected a square board"
    );
}

fn part1(board: &[Vec<u8>]) -> usize {
    assert_square(board);

    let mut connections = connections(board);
    propagate(&mut connections);
    let reconstructed = reconstruct(&connections);

    cost(&reconstructed)
}

fn part2(board: &[Vec<u8>]) -> usize {
    assert_square(board);

    let mut connections = connections(board);
    propagate(&mut connections);
    let reconstructed = reconstruct(&connections);

    cost(&reconstructed)
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = parse(SAMPLE_FILE)?;
    let input = parse(INPUT_FILE)?;

    //region Part 1
    println!("=== Part 1 ===");

    let expected = [290521, 50104, 1853455];
    assert_eq!(sample.len(), expected.len(), "part 1 sample count");
    for (i, (board, expected)) in sample.iter().zip(expected).enumerate() {
        let actual = part1(board);
        assert_eq!(expected, actual, "sample: {i}");
    }

    for board in &input {
        let result = time_snippet!(part1(board));
        println!("Result = {result}");
    }
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let expected = [662985, 50104, 2663193];
    assert_eq!(sample.len(), expected.len(), "part 2 sample count");
    for (i, (board, expected)) in sample.iter().zip(expected).enumerate() {
        let actual = part2(board);
        assert_eq!(expected, actual, "sample: {i}");
    }

    for board in &input {
        let result = time_snippet!(part2(board));
        println!("Result = {result}");
    }
    //endregion

    Ok(())
}
