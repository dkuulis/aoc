use adv_code_2026::{read_lines, start_day};
use anyhow::{ensure, Context, Result};
use const_format::concatcp;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::path::Path;

const DAY: &str = "12";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];
}

struct RoomDistances {
    exits_per_side: usize,
    // Exit indices list N exits, then E, S, W. Within N/S, offsets run left to
    // right; within E/W, top to bottom. Opposite sides therefore align directly.
    // Store only reachable pairs of DISTINCT exits, once with the smaller index
    // first. Missing pairs mean None; every exit's distance to itself is Some(1).
    // Isolated exits need no allocation, but their indices remain valid.
    // Same-side pairs are important for paths that leave and reenter a neighbor.
    // Distances include the final step outside the destination.
    connections: HashMap<(usize, usize), usize>,
}

impl RoomDistances {
    fn new(exits_per_side: usize) -> Self {
        Self {
            exits_per_side,
            connections: HashMap::new(),
        }
    }

    fn insert(&mut self, from: usize, to: usize, distance: usize) {
        if from != to {
            self.connections
                .entry((from.min(to), from.max(to)))
                .and_modify(|old| *old = (*old).min(distance))
                .or_insert(distance);
        }
    }

    fn minimum_distance(&self, from: Side, to: Side) -> Option<usize> {
        if from == to {
            // Already standing on an opening on this side: just step outside.
            return (self.exits_per_side > 0).then_some(1);
        }
        // Match the canonical ordering of connection keys, regardless of which
        // direction the caller requests. Consider every offset on both sides.
        let (first_side, last_side) = (from.min(to) as usize, from.max(to) as usize);
        self.connections
            .iter()
            .filter_map(|(&(first, last), &distance)| {
                (first / self.exits_per_side == first_side
                    && last / self.exits_per_side == last_side)
                    .then_some(distance)
            })
            .min()
    }
}

struct Room {
    // Both definitions are square; all rooms in one input share the same size.
    // Each cell names a room to expand recursively.
    recursive: Vec<Vec<u8>>,
    // Terminal layout used without further expansion.
    leaf: Vec<Vec<u8>>,
}

fn parse(filename: impl AsRef<Path>) -> Result<HashMap<u8, Room>> {
    let lines = read_lines(filename)?;
    let groups: Vec<_> = lines
        .split(|line| line.trim().is_empty())
        .filter(|group| !group.is_empty())
        .collect();

    let (groups, _) = groups.as_chunks::<3>();

    let grid = |lines: &[String]| lines.iter().map(|line| line.as_bytes().to_vec()).collect();

    groups
        .iter()
        .map(|[header, recursive, leaf]| {
            let name = header[0]
                .strip_prefix("Room \"")
                .and_then(|header| header.strip_suffix("\":"))
                .context("invalid room header")?;
            Ok((
                name.as_bytes()[0],
                Room {
                    recursive: grid(recursive),
                    leaf: grid(leaf),
                },
            ))
        })
        .collect()
}

// Shortest distances between the four leaf openings, with one exit per side.
// Start on the entry border cell and include the final step outside the exit.
// None means no path exists.
fn leaf_distances(map: &[Vec<u8>]) -> RoomDistances {
    let size = map.len();
    // Exit indices run clockwise: north, east, south, west.
    // Each opening is the middle cell of its side.
    let exits = [
        (0, size / 2),
        (size / 2, size - 1),
        (size - 1, size / 2),
        (size / 2, 0),
    ];
    // Self-distances are implicit; searches store each reachable pair only once.
    let mut result = RoomDistances::new(1);

    // Paths are reversible, so three searches cover all six unordered pairs.
    for (source, &(y, x)) in exits.iter().enumerate().take(3) {
        // None also marks unvisited cells. Start at zero because we already
        // stand on the entry cell; stepping into the room has not happened yet.
        let mut distances = vec![vec![None; size]; size];
        distances[y][x] = Some(0);
        // A border opening has only one inward neighbor. Seed that cell so the
        // entry itself never needs to expand toward coordinates outside the map.
        let (inner_y, inner_x) = (y.clamp(1, size - 2), x.clamp(1, size - 2));
        if map[inner_y][inner_x] != b'.' {
            continue;
        }
        distances[inner_y][inner_x] = Some(1);
        let mut queue = VecDeque::from([(inner_y, inner_x, 1)]);

        // The FIFO queue visits cells in increasing distance from the entry.
        // Every move costs one step, so the first visit gives the shortest path.
        while let Some((y, x, steps)) = queue.pop_front() {
            // Other openings are endpoints. Their only inward neighbor has
            // already been visited, and leaving the map is counted afterward.
            if y == 0 || y == size - 1 || x == 0 || x == size - 1 {
                continue;
            }
            // Only interior cells expand, so all four neighbors are in bounds.
            for (ny, nx) in [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)] {
                // Only enter open, unvisited cells. Mark them before queuing so
                // another path cannot queue the same cell again.
                if map[ny][nx] == b'.' && distances[ny][nx].is_none() {
                    distances[ny][nx] = Some(steps + 1);
                    queue.push_back((ny, nx, steps + 1));
                }
            }
        }

        // Save pairs starting at this entry; reverse pairs have the same distance.
        for (to, &(y, x)) in exits.iter().enumerate().skip(source + 1) {
            // BFS reaches the exit cell. Add one more step to leave the room.
            // Unreachable exits have no entry in the sparse summary.
            if let Some(steps) = distances[y][x] {
                result.insert(source, to, steps + 1);
            }
        }
    }

    result
}

fn all_leaf_distances(rooms: &HashMap<u8, Room>) -> HashMap<u8, RoomDistances> {
    rooms
        .iter()
        .map(|(&name, room)| (name, leaf_distances(&room.leaf)))
        .collect()
}

// Nodes and neighbors are sparse maps: large exit indices do not allocate
// unused slots. Neighbor maps also combine parallel edges by their minimum cost.
type Graph = HashMap<usize, HashMap<usize, usize>>;

fn connect(graph: &mut Graph, from: usize, to: usize, cost: usize) {
    for (from, to) in [(from, to), (to, from)] {
        graph
            .entry(from)
            .or_default()
            .entry(to)
            .and_modify(|old| *old = (*old).min(cost))
            .or_insert(cost);
    }
}

// Expand one recursive definition using already calculated child summaries.
// An S x S grid of children with N exits per side produces S*N exits per side.
fn expand_recursive(room: &Room, children: &HashMap<u8, RoomDistances>) -> Result<RoomDistances> {
    let size = room.recursive.len();
    let tiles: Vec<_> = room
        .recursive
        .iter()
        .flatten()
        .map(|name| {
            children
                .get(name)
                .with_context(|| format!("undefined room {}", *name as char))
        })
        .collect::<Result<_>>()?;
    let n = tiles[0].exits_per_side;

    // Encode the cell and local exit in a node ID without allocating all IDs.
    let count = 4 * n;
    let node = |y: usize, x: usize, side: Side, offset: usize| {
        (y * size + x) * count + side as usize * n + offset
    };
    let decode_node = |node: usize| {
        let (cell, port) = (node / count, node % count);
        (cell / size, cell % size, Side::ALL[port / n], port % n)
    };
    let mut graph = Graph::new();
    for (cell, tile) in tiles.iter().enumerate() {
        for (&(from, to), &distance) in &tile.connections {
            // End ON the other opening. Shared-boundary edges below account
            // for the step into the next child, so do not count it here too.
            connect(
                &mut graph,
                cell * count + from,
                cell * count + to,
                distance - 1,
            );
        }
    }

    // Connect matching openings only when BOTH have an internal connection.
    // Otherwise the bridge ends in a dead end: that opening cannot reach any
    // other exit of its child and cannot help connect two outer boundary exits.
    // Iterate active nodes, never all 4N theoretical exits of every child.
    for from in graph.keys().copied().collect::<Vec<_>>() {
        let (y, x, side, offset) = decode_node(from);
        let to = match side {
            Side::East if x + 1 < size => Some(node(y, x + 1, Side::West, offset)),
            Side::South if y + 1 < size => Some(node(y + 1, x, Side::North, offset)),
            _ => None,
        };
        if let Some(to) = to.filter(|to| graph.contains_key(to)) {
            // Add each shared boundary once; connect adds both directions.
            connect(&mut graph, from, to, 1);
        }
    }

    let mut result = RoomDistances::new(size * n);
    // Map active outer nodes to their exit indices in the expanded room.
    // All other outer exits remain implicit isolated exits in the summary.
    let boundary: HashMap<_, _> = graph
        .keys()
        .filter_map(|&node| {
            let (y, x, side, offset) = decode_node(node);
            let position = match side {
                Side::North if y == 0 => x,
                Side::East if x == size - 1 => y,
                Side::South if y == size - 1 => x,
                Side::West if x == 0 => y,
                _ => return None,
            };
            Some((
                node,
                side as usize * result.exits_per_side + position * n + offset,
            ))
        })
        .collect();

    simplify_graph(&mut graph, &boundary);
    let mut boundary: Vec<_> = boundary
        .into_iter()
        .filter(|(node, _)| !graph[node].is_empty())
        .collect();
    boundary.sort_unstable_by_key(|&(_, exit)| exit);
    for (index, &(source, from)) in boundary.iter().enumerate() {
        let distances = shortest_paths(&graph, source);
        for &(target, to) in boundary.iter().skip(index + 1) {
            if let Some(&steps) = distances.get(&target) {
                // Restore the final step outside the expanded room, once only.
                result.insert(from, to, steps + 1);
            }
        }
    }
    Ok(result)
}

fn simplify_graph(graph: &mut Graph, boundary: &HashMap<usize, usize>) {
    let mut queue: VecDeque<_> = graph.keys().copied().collect();
    while let Some(node) = queue.pop_front() {
        // Never remove an outer exit: callers may need to enter or leave there.
        if boundary.contains_key(&node) {
            continue;
        }
        let Some(neighbors) = graph.get(&node) else {
            continue;
        };
        if neighbors.len() > 2 {
            continue;
        }
        // Take ownership of the removed map instead of copying it into a vector.
        let neighbors = graph.remove(&node).unwrap();
        for next in neighbors.keys() {
            graph.get_mut(next).unwrap().remove(&node);
        }
        let mut edges = neighbors.iter();
        if let (Some((&a, &first)), Some((&b, &second))) = (edges.next(), edges.next()) {
            // Short-circuit an internal point-to-point connection. The direct
            // edge has the combined cost; any shorter parallel edge is retained.
            connect(graph, a, b, first + second);
        }
        // With zero/one neighbor this was a dead end, so no replacement is needed.
        // Removing it may turn a branching neighbor into another corridor or end.
        queue.extend(neighbors.into_keys());
    }
}

fn shortest_paths(graph: &Graph, source: usize) -> HashMap<usize, usize> {
    // Contracted corridors have different costs, so use Dijkstra rather than BFS.
    // Only reached nodes get a distance entry; omitted nodes mean unreachable.
    let mut distances = HashMap::from([(source, 0)]);
    let mut queue = BinaryHeap::from([Reverse((0, source))]);
    while let Some(Reverse((steps, node))) = queue.pop() {
        if distances.get(&node) != Some(&steps) {
            continue; // A shorter route was found after this entry was queued.
        }
        for (&next, &cost) in &graph[&node] {
            let distance = steps + cost;
            if distances.get(&next).is_none_or(|&old| distance < old) {
                distances.insert(next, distance);
                queue.push(Reverse((distance, next)));
            }
        }
    }
    distances
}

// Depth 0 uses leaf distances; each further level expands every recursive grid
// using the previous level's summaries. Cyclic room references are fine because
// expansion always stops at the requested depth.
fn expanded_distances(
    rooms: &HashMap<u8, Room>,
    depth: usize,
) -> Result<HashMap<u8, RoomDistances>> {
    let mut distances = all_leaf_distances(rooms);
    for _ in 0..depth {
        distances = rooms
            .iter()
            .map(|(&name, room)| Ok((name, expand_recursive(room, &distances)?)))
            .collect::<Result<_>>()?;
    }
    Ok(distances)
}

fn part1(rooms: &HashMap<u8, Room>) -> Result<usize> {
    let expanded = expanded_distances(rooms, 9)?;
    let room = expanded
        .get(&b'T')
        .context("room T is not defined")?;
    let distance = room
        .minimum_distance(Side::West, Side::East)
        .context("room T has no west-to-east path after expansions")?;

    // Room summaries include stepping outside the destination opening. The maze
    // ends on that opening, so omit the final step outside the whole maze.
    Ok(distance - 1)
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = parse(SAMPLE_FILE)?;
    let input = parse(INPUT_FILE)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = part1(&sample)?;
    assert_eq!(19472200, actual);

    let result = part1(&input)?;
    println!("Result = {result}");
    //endregion

    Ok(())
}
