use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Robot,
    Path,
    Crystal,
    Shelter,
}
impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '@' => Self::Robot,
            '#' => Self::Crystal,
            '.' => Self::Path,
            'S' => Self::Shelter,
            _ => panic!("Not a recognized tile"),
        }
    }
}

impl From<&Tile> for char {
    fn from(value: &Tile) -> char {
        match value {
            Tile::Robot => '@',
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Shelter => 'S',
        }
    }
}

type Region = Vec<Vec<Tile>>;
fn parse_input(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.chars().map(Tile::from).collect())
                .collect()
        })
        .collect()
}

type Position = (usize, usize);
fn find_tile_type(region: &Region, tile_type: Tile) -> Vec<Position> {
    let mut tiles = Vec::new();
    for (i, row) in region.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            if *tile == tile_type {
                tiles.push((i, j))
            }
        }
    }
    tiles
}
fn find_robots(region: &Region) -> Vec<Position> {
    find_tile_type(region, Tile::Robot)
}

fn find_shelters(region: &Region) -> Vec<Position> {
    find_tile_type(region, Tile::Shelter)
}

const NEIGHBOURS: [(usize, usize); 4] = [(usize::MAX, 0), (0, 1), (1, 0), (0, usize::MAX)];

fn get_ns(pos: Position) -> Vec<Position> {
    let (x, y) = pos;
    NEIGHBOURS
        .into_iter()
        .map(|(dx, dy)| (x.wrapping_add(dx), y.wrapping_add(dy)))
        .collect()
}

fn find_shortest_path(region: &Region, robot: Position, shelters: &[Position]) -> usize {
    let (rows, cols) = (region.len(), region[0].len());
    let mut visited = vec![vec![false; cols]; rows];
    let mut it = 0;
    let mut bfs = vec![robot];

    let is_shelter = |pos: Position| shelters.contains(&pos);
    'outer: loop {
        let mut new_bfs = vec![];

        for pos in bfs {
            if is_shelter(pos) {
                break 'outer;
            }
            let (x, y) = pos;
            visited[x][y] = true;

            get_ns(pos)
                .into_iter()
                .filter(|(x, y)| !visited[*x][*y])
                .filter(|(x, y)| region[*x][*y] != Tile::Crystal)
                .for_each(|new_pos| new_bfs.push(new_pos));
        }

        bfs = new_bfs;
        it += 1;
    }

    it
}

fn fewest_instructions(region: Region) -> usize {
    let shelters = find_shelters(&region);
    find_robots(&region)
        .into_iter()
        .map(|robot| find_shortest_path(&region, robot, &shelters))
        .sum()
}

fn part1(input: &str) -> usize {
    let regions = parse_input(input);

    regions
        .into_iter()
        .map(fewest_instructions)
        .product::<usize>()
}

// PART 2  -----------------
fn max_from_robot_distances(robots: &[Position], distance_map: &[Vec<usize>]) -> usize {
    robots
        .iter()
        .map(|&(x, y)| distance_map[x][y])
        .max()
        .expect("There is at least one robot in the region")
}

fn get_distance_map(shelters: &[Position], region: &Region) -> Vec<Vec<usize>> {
    let mut distance_map = vec![vec![usize::MAX; region[0].len()]; region.len()];
    let mut visited = vec![vec![false; region[0].len()]; region.len()];
    let mut it = 0;
    let mut positions: Vec<_> = shelters.to_vec();
    while !positions.is_empty() {
        let mut new_positions = vec![];
        positions.into_iter().for_each(|(x, y)| {
            visited[x][y] = true;
            distance_map[x][y] = it;
            NEIGHBOURS
                .into_iter()
                .map(|(dx, dy)| (x.wrapping_add(dx), y.wrapping_add(dy)))
                .filter(|&(x, y)| region[x][y] != Tile::Crystal)
                .filter(|&(x, y)| !visited[x][y])
                .for_each(|pos| new_positions.push(pos))
        });
        positions = new_positions;
        it += 1;
    }

    distance_map
}

fn move_robots(direction: (usize, usize), robots: &[Position], region: &Region) -> Vec<Position> {
    let (dx, dy) = direction;
    robots
        .iter()
        .map(|&(x, y)| {
            let (new_x, new_y) = (x.wrapping_add(dx), y.wrapping_add(dy));
            if region[new_x][new_y] == Tile::Crystal {
                (x, y)
            } else {
                (new_x, new_y)
            }
        })
        .collect()
}

fn are_all_robots_in_shelters(robots: &[Position], shelters: &[Position]) -> bool {
    robots
        .iter()
        .zip(shelters)
        .all(|(first, second)| first == second)
}

fn fewest_broadcast_instructions(region: Region) -> usize {
    let robots = find_robots(&region);
    let shelters = find_shelters(&region);
    let distance_map = get_distance_map(&shelters, &region);
    let max_distance = max_from_robot_distances(&robots, &distance_map);

    let mut visited: HashSet<Vec<Position>> = HashSet::new();

    let mut pq = BinaryHeap::from([Reverse((max_distance, Reverse(0usize), robots))]);

    while let Some(Reverse((_, Reverse(instructions), robots))) = pq.pop() {
        if visited.contains(&robots) {
            continue;
        }
        if are_all_robots_in_shelters(&robots, &shelters) {
            println!("Instructions: {instructions}");
            return instructions;
        }
        visited.insert(robots.clone());

        for direction in NEIGHBOURS {
            let new_robots = move_robots(direction, &robots, &region);
            // Cannot move into all crystals because it does not do anything
            // and cannot just stay in place
            if new_robots == robots {
                continue;
            }
            let max_distance = max_from_robot_distances(&new_robots, &distance_map);
            pq.push(Reverse((
                instructions + 1 + max_distance, // A*
                Reverse(instructions + 1),
                new_robots,
            )));
        }
    }

    panic!("There is no set of broadcast instructions that leads all robots to shelters")
}

fn part2(input: &str) -> usize {
    let regions = parse_input(input);

    regions
        .into_iter()
        .map(fewest_broadcast_instructions)
        .product::<usize>()
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp: 48384", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (test): {} exp: 11424", part2(test));
    println!("Part 2 (input): {}", part2(input));
}
