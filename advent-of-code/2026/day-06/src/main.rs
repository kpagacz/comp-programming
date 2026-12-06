// https://adventofcode.com/2026/day/6
use std::collections::HashMap;

fn parse_input(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut map = HashMap::new();
    input.lines().for_each(|line| {
        let (source, destinations) = line.split_once('-').unwrap();
        let source = source.parse::<usize>().unwrap();
        destinations.split(',').for_each(|destination| {
            let destination = destination.parse::<usize>().unwrap();
            map.entry(source)
                .or_insert(Vec::default())
                .push(destination);
            map.entry(destination)
                .or_insert(Vec::default())
                .push(source);
        })
    });
    map
}

fn reconstruct_square(graph: &HashMap<usize, Vec<usize>>) -> Vec<Vec<usize>> {
    // Because the square side length is guaranteed to be a positive integer
    let side_length = (graph.len() as f32).sqrt() as usize;
    let mut square = vec![vec![usize::MAX; side_length]; side_length];

    fn find_corners(graph: &HashMap<usize, Vec<usize>>) -> Vec<usize> {
        graph
            .iter()
            .filter(|(_, ns)| ns.len() == 2)
            .map(|(key, _)| *key)
            .collect()
    }

    let nodes = graph.keys().cloned().collect::<Vec<_>>();
    let max_node = *nodes.iter().max().unwrap();
    let mut seen = vec![false; max_node + 1];
    let corners = find_corners(graph);
    assert!(corners.len() == 4); // Square must have 4 corners
    let first_corner = corners[0];
    square[0][0] = first_corner;
    seen[first_corner] = true;

    for i in 0..side_length {
        for j in 0..side_length {
            if i == 0 && j == 0 {
                continue;
            }

            let neighbours_of_above_node = square
                .get(i.wrapping_sub(1))
                .and_then(|row| row.get(j))
                .and_then(|above| graph.get(above));
            let neighbours_of_left_node = square
                .get(i)
                .and_then(|row| row.get(j.wrapping_sub(1)))
                .and_then(|to_left| graph.get(to_left));

            let mut intersection = match (neighbours_of_above_node, neighbours_of_left_node) {
                (None, None) => vec![],
                (Some(v), None) | (None, Some(v)) => v.clone(),
                (Some(a), Some(b)) => a.iter().filter(|e| b.contains(*e)).copied().collect(),
            };
            intersection.retain(|&el| !seen[el]);

            // If we are filling one of the borders, we need to further filter candidates that have
            // only < 4 neighbours, because candidates with 4 neighbours are inside the square
            if i == 0 || j == 0 {
                intersection.retain(|el| {
                    graph
                        .get(el)
                        .expect("We just filled the graph with this")
                        .len()
                        < 4
                });
            }

            let first = *intersection
                .first()
                .expect("There's at least one node because it's a grid");
            square[i][j] = first;
            seen[first] = true;
        }
    }

    square
}

fn pretty_print_square(square: &[Vec<usize>]) {
    let text = square
        .iter()
        .map(|row| {
            row.iter()
                .map(|num| format!("{num:4}"))
                .collect::<Vec<_>>()
                .join("  ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    println!("{text}");
}

fn part1(input: &str) -> usize {
    let graph = parse_input(input);
    let square = reconstruct_square(&graph);
    pretty_print_square(&square);
    square[square.len() / 2][square.len() / 2]
}

fn map_ids_to_coords(square: &[Vec<usize>]) -> Vec<(isize, isize)> {
    let mut map = vec![(0, 0); 9999];
    for (i, row) in square.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            map[*value] = (i as isize, j as isize);
        }
    }
    map
}

fn part2(input: &str) -> (isize, isize) {
    fn calculate_distances(
        first: (isize, isize),
        second: (isize, isize),
        third: (isize, isize),
    ) -> [(isize, isize); 2] {
        let distance_1_2 = (second.0 - first.0, second.1 - first.1);
        let distance_1_3 = (third.0 - first.0, third.1 - first.1);
        [distance_1_2, distance_1_3]
    }

    // From the problem text
    const MAGIC_COORDINATES: [(isize, isize); 3] = [(47, 30), (29, 59), (56, 35)];

    let coords_1 = MAGIC_COORDINATES[0];
    let coords_2 = MAGIC_COORDINATES[1];
    let coords_3 = MAGIC_COORDINATES[2];

    let graph = parse_input(input);
    let square = reconstruct_square(&graph);
    let coords = map_ids_to_coords(&square);

    type Orientation = fn((isize, isize)) -> (isize, isize);
    const ORIENTATIONS: [Orientation; 8] = [
        |(a, b)| (a, b),   // identity
        |(a, b)| (-a, -b), // 180deg
        |(a, b)| (a, -b),  // flip along x
        |(a, b)| (-a, b),  // flip along y
        |(a, b)| (b, a),   // flip along main diagonal
        |(a, b)| (-b, a),  // 90deg counterclockwise
        |(a, b)| (b, -a),  // 90deg clockwise
        |(a, b)| (-b, -a), // flip along anti-diagonal
    ];

    let [dist_1_2, dist_1_3] = calculate_distances(coords[1], coords[2], coords[3]);
    let [target_1_2, target_1_3] = calculate_distances(coords_1, coords_2, coords_3);

    let orientation_matrix = ORIENTATIONS
        .into_iter()
        .find(|m| m(dist_1_2) == target_1_2 && m(dist_1_3) == target_1_3)
        .expect("One orientation must match");
    let shift = (
        coords_1.0 - orientation_matrix(coords[1]).0,
        coords_1.1 - orientation_matrix(coords[1]).1,
    );

    (
        orientation_matrix(coords[2026]).0 + shift.0,
        orientation_matrix(coords[2026]).1 + shift.1,
    )
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp 6", part1(test));
    println!("Part 1 (input): {}", part1(input));

    let coords_2026 = part2(input);
    println!("Part 2 (input): {},{}", coords_2026.0, coords_2026.1);
}
