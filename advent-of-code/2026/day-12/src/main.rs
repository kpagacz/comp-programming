#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Free,
    Wall,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Free,
            '#' => Self::Wall,
            _ => panic!("Not part of tiles"),
        }
    }
}

impl From<&Tile> for char {
    fn from(value: &Tile) -> Self {
        match value {
            Tile::Free => '.',
            Tile::Wall => '#',
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Tile>>,
}

impl Room {
    fn size(&self, mundane: bool) -> (usize, usize) {
        if mundane {
            (self.mundane.len(), self.mundane[0].len())
        } else {
            (self.recursive.len(), self.recursive[0].len())
        }
    }

    fn new(recursive: Vec<Vec<char>>, mundane: Vec<Vec<Tile>>) -> Self {
        Self { recursive, mundane }
    }
}

fn parse_input(input: &str) -> (Vec<char>, Vec<Room>) {
    input
        .split("\n\n\n")
        .map(|room_lines| {
            let mut it = room_lines.split("\n\n");
            let (Some(name), Some(rec), Some(mundane)) = (it.next(), it.next(), it.next()) else {
                panic!("Not a proper room");
            };

            let name = name
                .strip_prefix("Room \"")
                .unwrap()
                .strip_suffix("\":")
                .unwrap()
                .as_bytes()[0] as char;
            let rec = rec.lines().map(|row| row.chars().collect()).collect();
            let mundane = mundane
                .lines()
                .map(|line| line.chars().map(Tile::from).collect())
                .collect();

            (name, Room::new(rec, mundane))
        })
        .unzip()
}

fn assert_all_same_size(rooms: &[Room]) {
    let mut size = Option::None;
    let same_sizes = rooms.iter().all(|room| {
        if let Some(room_size) = size {
            room_size == (room.size(true), room.size(false))
        } else {
            size = Some((room.size(true), room.size(false)));
            true
        }
    });
    let Some((recursive, mundane)) = size else {
        panic!("No rooms with sizes found!");
    };
    assert!(
        recursive == mundane,
        "Mundane and recursive sizes are not same"
    );
    assert!(same_sizes, "Rooms are not squares and same sizes");
}

fn assert_exits_in_middle(rooms: &[Room]) {
    let side_length = rooms
        .iter()
        .next()
        .expect("There is at least one room")
        .size(true)
        .0;
    let in_middle = rooms.iter().all(|room| {
        let middle = side_length / 2;
        let mundane = &room.mundane;
        mundane[0][middle] == Tile::Free
            && mundane[middle][0] == Tile::Free
            && mundane[middle][side_length - 1] == Tile::Free
            && mundane[side_length - 1][middle] == Tile::Free
    });
    assert!(
        in_middle,
        "Exits are not in the middle of all mundane rooms"
    );
}

fn assert_assumptions(rooms: &[Room]) {
    assert_all_same_size(rooms);
    assert_exits_in_middle(rooms);
}

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];

    fn opposite(self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    /// The neighbouring position; wraps around to a huge number when stepping
    /// off the top or left, so a `< size` check catches every out-of-bounds step.
    fn step(self, (row, col): (usize, usize)) -> (usize, usize) {
        match self {
            Direction::North => (row.wrapping_sub(1), col),
            Direction::East => (row, col + 1),
            Direction::South => (row + 1, col),
            Direction::West => (row, col.wrapping_sub(1)),
        }
    }
}

/// A doorway: the wall it is on and its position along that wall
/// (left to right on N/S walls, top to bottom on E/W walls).
type Door = (Direction, usize);

/// The doors of a room that lead somewhere, and the shortest distances
/// between them inside the room (`u64::MAX` = not reachable).
struct SolvedRoom {
    doors: Vec<Door>,
    distances: Vec<Vec<u64>>,
}

impl SolvedRoom {
    /// Drops doors that do not reach any other door: walking in through them
    /// leads nowhere, and keeping them would grow the rooms exponentially.
    fn new(doors: Vec<Door>, distances: Vec<Vec<u64>>) -> Self {
        let leads_somewhere =
            |a: usize| (0..doors.len()).any(|b| b != a && distances[a][b] != u64::MAX);
        let kept: Vec<usize> = (0..doors.len()).filter(|&a| leads_somewhere(a)).collect();

        Self {
            doors: kept.iter().map(|&a| doors[a]).collect(),
            distances: kept
                .iter()
                .map(|&a| kept.iter().map(|&b| distances[a][b]).collect())
                .collect(),
        }
    }
}

fn bfs(tiles: &[Vec<Tile>], start: (usize, usize)) -> Vec<Vec<u64>> {
    let size = tiles.len();
    let mut dist = vec![vec![u64::MAX; size]; size];
    dist[start.0][start.1] = 0;
    let mut queue = VecDeque::from([start]);

    while let Some(pos) = queue.pop_front() {
        for direction in Direction::ALL {
            let (row, col) = direction.step(pos);
            if row < size
                && col < size
                && tiles[row][col] == Tile::Free
                && dist[row][col] == u64::MAX
            {
                dist[row][col] = dist[pos.0][pos.1] + 1;
                queue.push_back((row, col));
            }
        }
    }
    dist
}

fn dijkstra(edges: &[Vec<(usize, u64)>], start: usize) -> Vec<u64> {
    let mut dist = vec![u64::MAX; edges.len()];
    dist[start] = 0;
    let mut heap = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((d, node))) = heap.pop() {
        if d > dist[node] {
            continue;
        }
        for &(next, w) in &edges[node] {
            if d + w < dist[next] {
                dist[next] = d + w;
                heap.push(Reverse((d + w, next)));
            }
        }
    }
    dist
}

/// Level 0: a mundane room has one door in the middle of each wall.
fn solve_mundane_room(room: &Room) -> SolvedRoom {
    let size = room.mundane.len();
    let mid = size / 2;
    let door_tiles = [(0, mid), (mid, size - 1), (size - 1, mid), (mid, 0)]; // N, E, S, W

    let doors = Direction::ALL.iter().map(|&side| (side, 0)).collect();
    let distances = door_tiles
        .iter()
        .map(|&start| {
            let dist = bfs(&room.mundane, start);
            door_tiles
                .iter()
                .map(|&(row, col)| dist[row][col])
                .collect()
        })
        .collect();
    SolvedRoom::new(doors, distances)
}

/// Level k: a room laid out as a grid of solved level k-1 rooms.
/// `child_doors_per_wall` is how many door positions a child has on each wall.
fn solve_recursive_room(
    layout: &[Vec<usize>],
    children: &[SolvedRoom],
    child_doors_per_wall: usize,
) -> SolvedRoom {
    let size = layout.len();
    let child_at = |(row, col): (usize, usize)| &children[layout[row][col]];

    // Every door of every child room is a node in one graph.
    let mut nodes: HashMap<((usize, usize), Door), usize> = HashMap::new();
    for row in 0..size {
        for col in 0..size {
            for &door in &child_at((row, col)).doors {
                let id = nodes.len();
                nodes.insert(((row, col), door), id);
            }
        }
    }

    let mut edges = vec![vec![]; nodes.len()];
    let mut outer_doors: Vec<(Door, usize)> = vec![]; // doors of this room, with their node

    for row in 0..size {
        for col in 0..size {
            let pos = (row, col);
            let child = child_at(pos);
            for (a, &door) in child.doors.iter().enumerate() {
                let node = nodes[&(pos, door)];

                // Walk through the child room to one of its other doors.
                for (b, &other) in child.doors.iter().enumerate() {
                    if a != b && child.distances[a][b] != u64::MAX {
                        edges[node].push((nodes[&(pos, other)], child.distances[a][b]));
                    }
                }

                // Step through the doorway into the neighbouring child, if any.
                let (side, idx) = door;
                let (n_row, n_col) = side.step(pos);
                if n_row < size && n_col < size {
                    if let Some(&across) = nodes.get(&((n_row, n_col), (side.opposite(), idx))) {
                        edges[node].push((across, 1));
                    }
                } else {
                    let child_offset = match side {
                        Direction::North | Direction::South => col,
                        Direction::East | Direction::West => row,
                    };
                    outer_doors.push(((side, child_offset * child_doors_per_wall + idx), node));
                }
            }
        }
    }

    let doors = outer_doors.iter().map(|&(door, _)| door).collect();
    let distances = outer_doors
        .iter()
        .map(|&(_, start)| {
            let dist = dijkstra(&edges, start);
            outer_doors.iter().map(|&(_, end)| dist[end]).collect()
        })
        .collect();
    SolvedRoom::new(doors, distances)
}

fn part1(input: &str, expansions: u32) -> u64 {
    let (names, rooms) = parse_input(input);
    assert_assumptions(&rooms);

    let id = |name: char| names.iter().position(|&n| n == name).expect("room exists");
    let layouts: Vec<Vec<Vec<usize>>> = rooms
        .iter()
        .map(|room| {
            room.recursive
                .iter()
                .map(|row| row.iter().map(|&name| id(name)).collect())
                .collect()
        })
        .collect();
    let size = layouts[0].len();

    // Solve every room one level deeper each time, from the level below.
    let mut solved: Vec<SolvedRoom> = rooms.iter().map(solve_mundane_room).collect();
    for level in 0..expansions {
        let doors_per_wall = size.pow(level);
        solved = layouts
            .iter()
            .map(|layout| solve_recursive_room(layout, &solved, doors_per_wall))
            .collect();
    }

    // T's layout holds rooms of level `expansions`, so solve T on top of them.
    let workshop = solve_recursive_room(&layouts[id('T')], &solved, size.pow(expansions));

    let mut best = u64::MAX;
    for (a, &(from, _)) in workshop.doors.iter().enumerate() {
        for (b, &(to, _)) in workshop.doors.iter().enumerate() {
            if from == Direction::West && to == Direction::East {
                best = best.min(workshop.distances[a][b]);
            }
        }
    }
    best
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test, 0 expansions): {} exp: 40", part1(test, 0));
    println!("Part 1 (test): {} exp: 19472200", part1(test, 8));
    println!("Part 1 (input): {}", part1(input, 8));
}
