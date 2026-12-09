// https://adventofcode.com/2026/day/9
use std::ops::{Deref, DerefMut};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    LeftDown,
    LeftUp,
    RightUp,
    RightDown,
}

impl From<char> for Trace {
    fn from(value: char) -> Trace {
        match value {
            '.' => Trace::Damaged,
            '#' => Trace::Obstruction,
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'J' => Trace::LeftUp,
            'F' => Trace::RightDown,
            '7' => Trace::LeftDown,
            'L' => Trace::RightUp,
            _ => panic!("Unknown board entity!"),
        }
    }
}

impl From<&Trace> for char {
    fn from(value: &Trace) -> char {
        match value {
            Trace::Damaged => '.',
            Trace::Obstruction => '#',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::LeftUp => 'J',
            Trace::RightDown => 'F',
            Trace::LeftDown => '7',
            Trace::RightUp => 'L',
        }
    }
}

struct Board(Vec<Vec<Trace>>);
impl Deref for Board {
    type Target = Vec<Vec<Trace>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Board {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for row in self.iter() {
            let row: String = row.iter().map(char::from).collect();
            writeln!(f, "{row}")?;
        }
        Ok(())
    }
}

// Adds another layer with obstructions around the board
fn parse_input(input: &str) -> Board {
    let mut board: Vec<Vec<Trace>> = input
        .lines()
        .map(|line| line.chars().map(Trace::from).collect())
        .collect();

    let cols = board[0].len();
    board.insert(0, vec![Trace::Obstruction; cols]);
    board.push(vec![Trace::Obstruction; cols]);

    board.iter_mut().for_each(|row| {
        row.insert(0, Trace::Obstruction);
        row.push(Trace::Obstruction);
    });

    Board(board)
}

// Returns neighbours as: N, E, S, W
fn get_neighbours(board: &[Vec<Trace>], pos: (usize, usize)) -> [Trace; 4] {
    debug_assert!(pos.0 > 0 && pos.0 < board.len() - 1);
    debug_assert!(pos.1 > 0 && pos.1 < board[0].len() - 1);

    let (row, col) = pos;
    [
        board[row - 1][col],
        board[row][col + 1],
        board[row + 1][col],
        board[row][col - 1],
    ]
}

fn connects_south(trace: Trace) -> bool {
    matches!(trace, Trace::Vertical | Trace::RightDown | Trace::LeftDown)
}
fn connects_west(trace: Trace) -> bool {
    matches!(trace, Trace::Horizontal | Trace::LeftUp | Trace::LeftDown)
}
fn connects_north(trace: Trace) -> bool {
    matches!(trace, Trace::Vertical | Trace::LeftUp | Trace::RightUp)
}
fn connects_east(trace: Trace) -> bool {
    matches!(trace, Trace::Horizontal | Trace::RightUp | Trace::RightDown)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Open,   // when the pipe must go there
    Closed, // when it's obstructed in some way
    Free,   // when it's .
}

fn side(neighbour: Trace, opens: fn(Trace) -> bool) -> Side {
    if neighbour == Trace::Damaged {
        Side::Free
    } else if opens(neighbour) {
        Side::Open
    } else {
        Side::Closed
    }
}

// Which sides a tile opens to, in N, E, S, W order
fn opens(trace: Trace) -> [bool; 4] {
    match trace {
        Trace::Vertical => [true, false, true, false],
        Trace::Horizontal => [false, true, false, true],
        Trace::LeftDown => [false, false, true, true],
        Trace::LeftUp => [true, false, false, true],
        Trace::RightUp => [true, true, false, false],
        Trace::RightDown => [false, true, true, false],
        Trace::Obstruction | Trace::Damaged => [false; 4],
    }
}

// All trace tiles consistent with the neighbours (given as N, E, S, W).
// A tile fits if no side breaks the rule:
//   Open   + unused -> reject (neighbour's wire would point at nothing)
//   Closed + used   -> reject (we'd point at something that doesn't open back)
//   Free           -> anything goes
fn fitting_tiles(neighbours: [Trace; 4]) -> Vec<Trace> {
    let [north, east, south, west] = neighbours;
    let states = [
        side(north, connects_south),
        side(east, connects_west),
        side(south, connects_north),
        side(west, connects_east),
    ];

    [
        Trace::Vertical,
        Trace::Horizontal,
        Trace::LeftDown,
        Trace::LeftUp,
        Trace::RightUp,
        Trace::RightDown,
    ]
    .into_iter()
    .filter(|&t| {
        opens(t).into_iter().zip(states).all(|(uses, state)| {
            !matches!((state, uses), (Side::Open, false) | (Side::Closed, true))
        })
    })
    .collect()
}

// A damaged tile can be deduced when exactly one tile fits
fn deduce_trace(neighbours: [Trace; 4]) -> Trace {
    match fitting_tiles(neighbours)[..] {
        [only] => only,
        _ => Trace::Damaged,
    }
}

fn deduce_damaged(board: Board) -> Board {
    // Assume borders are filled with obstructions

    let mut board = board.0;
    loop {
        let mut changed = 0;

        for i in 1..board.len() - 1 {
            for j in 1..board[0].len() - 1 {
                if board[i][j] == Trace::Damaged {
                    let ns = get_neighbours(&board, (i, j));
                    board[i][j] = deduce_trace(ns);
                    if board[i][j] != Trace::Damaged {
                        changed += 1;
                    }
                }
            }
        }

        if changed == 0 {
            break;
        }
    }
    Board(board)
}

// Assumes board is padded with a border of obstructions
fn calculate_print_time(board: &Board) -> usize {
    let cost_of = |trace: Trace| match trace {
        Trace::Obstruction | Trace::Damaged => 0,
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::RightDown => 5,
        Trace::LeftDown => 7,
        Trace::RightUp => 11,
        Trace::LeftUp => 13,
    };

    const ROW_FACTOR: usize = 1;
    const COL_FACTOR: usize = 1000;
    let position_factor_of = |row: usize, col: usize| 1 + row * ROW_FACTOR + col * COL_FACTOR;

    let mut total_print_time = 0;
    for i in 1..board.len() - 1 {
        for j in 1..board[0].len() - 1 {
            total_print_time += cost_of(board[i][j]) * position_factor_of(i - 1, j - 1);
        }
    }

    total_print_time
}

fn part1(input: &str) -> usize {
    let board = parse_input(input);
    let partially_filled = deduce_damaged(board);
    calculate_print_time(&partially_filled)
}

// PART 2

type Position = (usize, usize);

fn merge_edges(source: usize, dest: usize, partners: &mut [usize]) -> Vec<(usize, usize)> {
    let source_partner = partners[source];
    let dest_partner = partners[dest];
    match (source_partner, dest_partner) {
        (usize::MAX, usize::MAX) => {
            // We create a new strand
            partners[source] = dest;
            partners[dest] = source;

            vec![(source, usize::MAX), (dest, usize::MAX)]
        }
        (usize::MAX, _) | (_, usize::MAX) => {
            // We extend a strand
            let (extended_edge, free_edge) = if source_partner == usize::MAX {
                (dest, source)
            } else {
                (source, dest)
            };

            let extended_edge_partner = partners[extended_edge];
            partners[extended_edge] = usize::MAX;
            partners[extended_edge_partner] = free_edge;
            partners[free_edge] = extended_edge_partner;

            vec![
                (free_edge, usize::MAX),
                (extended_edge, extended_edge_partner),
                (extended_edge_partner, extended_edge),
            ]
        }
        _ => {
            // Both are strands case
            partners[source_partner] = dest_partner;
            partners[dest_partner] = source_partner;
            partners[source] = usize::MAX;
            partners[dest] = usize::MAX;

            vec![
                (source, source_partner),
                (dest, dest_partner),
                (source_partner, source),
                (dest_partner, dest),
            ]
        }
    }
}

fn edge_id_of(pos: Position, south: bool, board: &Board) -> usize {
    2 * (board[0].len() * pos.0 + pos.1) + if south { 1 } else { 0 }
}

fn find_edge_partners(board: &Board) -> Vec<usize> {
    let mut partners = vec![usize::MAX; 2 * board[0].len() * board.len()];
    for i in 1..board.len() - 1 {
        for j in 1..board[0].len() - 1 {
            let (north_edge, east_edge, south_edge, west_edge) = (
                edge_id_of((i - 1, j), true, board),
                edge_id_of((i, j), false, board),
                edge_id_of((i, j), true, board),
                edge_id_of((i, j - 1), false, board),
            );
            match board[i][j] {
                Trace::Damaged | Trace::Obstruction => vec![],
                Trace::Vertical => merge_edges(north_edge, south_edge, &mut partners),
                Trace::Horizontal => merge_edges(east_edge, west_edge, &mut partners),
                Trace::RightUp => merge_edges(east_edge, north_edge, &mut partners),
                Trace::RightDown => merge_edges(east_edge, south_edge, &mut partners),
                Trace::LeftUp => merge_edges(west_edge, north_edge, &mut partners),
                Trace::LeftDown => merge_edges(west_edge, south_edge, &mut partners),
            };
        }
    }
    partners
}

fn find_damaged(board: &Board) -> Vec<Position> {
    let mut damaged_pos = Vec::new();
    for i in 0..board.len() {
        for j in 0..board[0].len() {
            if board[i][j] == Trace::Damaged {
                damaged_pos.push((i, j));
            }
        }
    }
    damaged_pos
}

fn raster_order_fill(mut board: Board) -> Board {
    let mut edge_partners = find_edge_partners(&board);
    let damaged_tiles = find_damaged(&board);

    fn fill_backtrack(
        current: usize,
        damaged_tiles: &[Position],
        board: &mut Board,
        partners: &mut [usize],
    ) -> bool {
        if current == damaged_tiles.len() {
            assert!(
                partners.iter().all(|&p| p == usize::MAX),
                "Search finished with dangling edges left"
            );
            return true;
        }

        let (row, col) = damaged_tiles[current];
        // Edges in N, E, S, W order, matching `opens`
        let edges = [
            edge_id_of((row - 1, col), true, board),
            edge_id_of((row, col), false, board),
            edge_id_of((row, col), true, board),
            edge_id_of((row, col - 1), false, board),
        ];

        for candidate in fitting_tiles(get_neighbours(board, (row, col))) {
            // The two edges this tile uses, picked out by its `opens` array
            let mut used = edges
                .into_iter()
                .zip(opens(candidate))
                .filter(|&(_, uses)| uses)
                .map(|(edge, _)| edge);
            let (source, dest) = (used.next().unwrap(), used.next().unwrap());
            if current != damaged_tiles.len() - 1 && partners[source] == dest {
                continue;
            }
            board[row][col] = candidate;

            let old_values = merge_edges(source, dest, partners);
            if fill_backtrack(current + 1, damaged_tiles, board, partners) {
                return true;
            }
            for (pos, value) in old_values {
                partners[pos] = value;
            }
            board[row][col] = Trace::Damaged;
        }

        false
    }

    fill_backtrack(0, &damaged_tiles, &mut board, &mut edge_partners);
    board
}

fn part2(input: &str) -> usize {
    let board = parse_input(input);
    let partially_filled = deduce_damaged(board);
    let filled = raster_order_fill(partially_filled);
    println!("{filled}");
    calculate_print_time(&filled)
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp: 1853455", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (test): {} exp: 2663193", part2(test));
    println!("Part 2 (input): {}", part2(input));
}

#[cfg(test)]
mod repro {
    use super::*;

    #[test]
    fn closes_small_loop() {
        let board = deduce_damaged(parse_input("F7\nL."));
        assert_eq!(board[2][2], Trace::LeftUp, "\n{board}");
    }

    #[test]
    fn west_neighbour_opening_east_is_not_a_wall() {
        let ns = [
            Trace::Obstruction,
            Trace::Damaged,
            Trace::Damaged,
            Trace::RightUp,
        ];
        assert_eq!(deduce_trace(ns), Trace::Damaged);
    }

    #[test]
    fn west_neighbour_without_east_opening_is_a_wall() {
        let ns = [
            Trace::Obstruction,
            Trace::Damaged,
            Trace::Damaged,
            Trace::LeftUp,
        ];
        assert_eq!(deduce_trace(ns), Trace::RightDown);
    }
}
