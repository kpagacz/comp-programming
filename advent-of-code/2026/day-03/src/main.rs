#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Forest {
    Ground,
    Tree,
}

fn parse_input(input: &str) -> Vec<Vec<Forest>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => Forest::Ground,
                    '#' => Forest::Tree,
                    _ => panic!("Not a forest"),
                })
                .collect()
        })
        .collect()
}

fn get_trees(row: &[Forest]) -> Vec<usize> {
    row.iter()
        .enumerate()
        .filter_map(|(pos, forest)| {
            if forest == &Forest::Tree {
                Some(pos)
            } else {
                None
            }
        })
        .collect()
}

fn get_new_corners(row: &[usize]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for i in 0..row.len() {
        for j in i + 1..row.len() {
            pairs.push((row[i], row[j]));
        }
    }
    pairs
}

fn get_prospective_corners(
    corners: (usize, usize),
    row: usize,
) -> ((usize, usize), (usize, usize)) {
    let distance = corners.1 - corners.0;
    let first = (row.wrapping_sub(distance), corners.0);
    let second = (row.wrapping_sub(distance), corners.1);
    (first, second)
}

fn process_row(forest: &[Vec<Forest>], row: usize) -> usize {
    let current_row = &forest[row];
    let m = forest.len();
    let n = forest[0].len();

    let trees = get_trees(current_row);
    // dbg!(format!("Trees: {trees:?}"));
    let new_corners = get_new_corners(&trees);
    // dbg!(format!("New corners: {new_corners:?}"));
    let mut squares = 0usize;
    for corners in new_corners {
        let (first, second) = get_prospective_corners(corners, row);
        if first.0 < m
            && second.0 < m
            && first.1 < n
            && second.1 < n
            && forest[first.0][first.1] == Forest::Tree
            && forest[second.0][second.1] == Forest::Tree
        {
            squares += 1;
        }
    }

    squares
}

fn part1(input: &str) -> usize {
    let forest = parse_input(input);
    let mut total = 0usize;

    for pos in 0..forest.len() {
        total += process_row(&forest, pos);
    }

    total
}

type Point = (usize, usize);

fn get_candidate_square_sides(forest: &[Vec<Forest>]) -> Vec<(Point, Point)> {
    let mut trees = Vec::default();

    for i in 0..forest.len() {
        (0..forest[0].len()).for_each(|j| {
            if forest[i][j] == Forest::Tree {
                trees.push((i, j));
            }
        });
    }

    let mut sides = Vec::default();
    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            sides.push((trees[i], trees[j]));
        }
    }
    sides
}

fn get_squares(side: (Point, Point)) -> Vec<(Point, Point, Point, Point)> {
    let (x1, y1) = side.0;
    let (x2, y2) = side.1;

    let first = (
        side.0,
        side.1,
        (
            x1.wrapping_sub(y2.wrapping_sub(y1)),
            y1.wrapping_add(x2.wrapping_sub(x1)),
        ),
        (
            x2.wrapping_add(y1.wrapping_sub(y2)),
            y2.wrapping_sub(x1.wrapping_sub(x2)),
        ),
    );
    let second = (
        side.0,
        side.1,
        (
            x1.wrapping_add(y2.wrapping_sub(y1)),
            y1.wrapping_sub(x2.wrapping_sub(x1)),
        ),
        (
            x2.wrapping_sub(y1.wrapping_sub(y2)),
            y2.wrapping_add(x1.wrapping_sub(x2)),
        ),
    );

    vec![first, second]
}

fn is_square_inside_forest(square: (Point, Point, Point, Point), forest_length: usize) -> bool {
    [square.0, square.1, square.2, square.3]
        .into_iter()
        .all(|(x, y)| x < forest_length && y < forest_length)
}

fn is_square_all_trees(square: (Point, Point, Point, Point), forest: &[Vec<Forest>]) -> bool {
    [square.0, square.1, square.2, square.3]
        .into_iter()
        .all(|(x, y)| forest[x][y] == Forest::Tree)
}

fn part2(input: &str) -> usize {
    let forest = parse_input(input);
    let candidate_ss = get_candidate_square_sides(&forest);

    candidate_ss
        .into_iter()
        .flat_map(get_squares)
        .filter(|square| is_square_inside_forest(*square, forest.len()))
        .filter(|square| is_square_all_trees(*square, &forest))
        .count()
        / 4
}

fn main() {
    let test = include_str!("../test");
    let test2 = include_str!("../test2");
    let input = include_str!("../input");
    println!("Part 1 (test): {}", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (test): {} exp: 6", part2(test));
    println!("Part 2 (test2): {} exp: 6", part2(test2));
    println!("Part 2 (input): {}", part2(input));
}
