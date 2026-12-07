mod gauss;
use std::collections::HashMap;

#[derive(Clone, Debug, Copy, PartialEq, Eq)]
enum Position<'a> {
    At(isize, isize),
    Offset(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

fn parse_input(input: &str) -> HashMap<&str, Vec<Position<'_>>> {
    fn parse_pair(pair: &str) -> (isize, isize) {
        let (first, second) = pair.split_once(',').expect("The pair from input is sound");
        (
            first
                .parse::<isize>()
                .expect("The coordinate is a valid number"),
            second
                .parse::<isize>()
                .expect("The coordinate is a valid number"),
        )
    }
    let mut graph: HashMap<&str, Vec<Position<'_>>> = HashMap::new();
    input.lines().for_each(|line| {
        let (name, rest) = line.split_once(" is ").expect("The input is sound");

        let pos = if let Some(coords) = rest.strip_prefix("at ") {
            let (first, second) = parse_pair(coords);
            Position::At(first, second)
        } else if let Some((offset, from)) = rest.split_once(" from ") {
            let (first, second) = parse_pair(offset);
            Position::Offset(first, second, from)
        } else if let Some((first, second)) = rest
            .strip_prefix("between ")
            .and_then(|rest| rest.split_once(" and "))
        {
            Position::Between(first, second)
        } else {
            panic!("Could not parse the coordinates of {name} {rest}")
        };

        graph.entry(name).or_default().push(pos);
    });
    graph
}

struct ItemLocator<'a> {
    parents: Vec<usize>,
    parents_delta: Vec<(isize, isize)>,
    nodes: Vec<&'a str>,
    nodes_map: HashMap<&'a str, usize>,
    unprocessed_between: Vec<(&'a str, &'a str, &'a str)>,
    unprocessed_offsets: Vec<(&'a str, isize, isize, &'a str)>,
}

impl<'a> ItemLocator<'a> {
    pub fn new(instructions: HashMap<&'a str, Vec<Position<'a>>>) -> Self {
        let (nodes, nodes_map) = Self::map_nodes(&instructions);
        let count = nodes.len();
        let (between, offset) = Self::sort_instructions(instructions);
        Self {
            parents: (0..count + 1).collect(), // because origin is here as well!
            parents_delta: vec![(0, 0); count + 1],
            nodes,
            nodes_map,
            unprocessed_between: between,
            unprocessed_offsets: offset,
        }
    }

    fn map_nodes(
        instructions: &HashMap<&'a str, Vec<Position<'a>>>,
    ) -> (Vec<&'a str>, HashMap<&'a str, usize>) {
        let mut nodes = vec!["ORIGIN"];
        let mut nodes_map = HashMap::from([("ORIGIN", 0)]);
        instructions.iter().for_each(|(key, instructions)| {
            fn add_if_not_present<'a>(
                key: &'a str,
                nodes: &mut Vec<&'a str>,
                nodes_map: &mut HashMap<&'a str, usize>,
            ) {
                if !nodes_map.contains_key(key) {
                    nodes_map.insert(key, nodes.len());
                    nodes.push(key);
                }
            }
            add_if_not_present(key, &mut nodes, &mut nodes_map);

            instructions
                .iter()
                .for_each(|instruction| match instruction {
                    Position::Between(first, second) => {
                        add_if_not_present(first, &mut nodes, &mut nodes_map);
                        add_if_not_present(second, &mut nodes, &mut nodes_map);
                    }
                    Position::Offset(_, _, from) => {
                        add_if_not_present(from, &mut nodes, &mut nodes_map);
                    }
                    _ => {}
                });
        });
        (nodes, nodes_map)
    }

    fn sort_instructions(
        instructions: HashMap<&'a str, Vec<Position<'a>>>,
    ) -> (
        Vec<(&'a str, &'a str, &'a str)>,
        Vec<(&'a str, isize, isize, &'a str)>,
    ) {
        let mut offset_instructions = Vec::new();
        let mut between_instructions = Vec::new();
        instructions.into_iter().for_each(|(node, instructions)| {
            instructions
                .into_iter()
                .for_each(|instruction| match instruction {
                    Position::At(x, y) => offset_instructions.push((node, x, y, "ORIGIN")),
                    Position::Between(first, second) => {
                        between_instructions.push((node, first, second))
                    }
                    Position::Offset(x, y, from) => offset_instructions.push((node, x, y, from)),
                })
        });
        (between_instructions, offset_instructions)
    }

    pub fn find(&mut self, target: &'a str) -> (isize, isize) {
        if !self.unprocessed_offsets.is_empty() {
            self.process_offset();
        }
        if !self.unprocessed_between.is_empty() {
            self.process_between();
        }

        let (origin_root, origin_delta) = self.root("ORIGIN");
        let (root, node_delta) = self.root(target);
        if origin_root != root {
            println!("Root not in the ORIGIN group - the coordinates are not absolute");
        }
        (
            -origin_delta.0 + node_delta.0,
            -origin_delta.1 + node_delta.1,
        )
    }

    fn root(&mut self, node: &str) -> (usize, (isize, isize)) {
        let node_pos = *self.nodes_map.get(node).expect("We put it there");
        let mut parent = self.parents[node_pos];
        let mut delta = self.parents_delta[node_pos];

        while parent != self.parents[parent] {
            delta = (
                delta.0 + self.parents_delta[parent].0,
                delta.1 + self.parents_delta[parent].1,
            );
            parent = self.parents[parent];
        }

        self.parents[node_pos] = parent;
        self.parents_delta[node_pos] = delta;

        (parent, delta)
    }

    fn merge(&mut self, first: &str, second: &str, from_first_to_second: (isize, isize)) {
        let (first_root, first_delta) = self.root(first);
        let (second_root, second_delta) = self.root(second);

        if first_root != second_root {
            self.parents[second_root] = first_root;
            self.parents_delta[second_root] = (
                first_delta.0 + from_first_to_second.0 - second_delta.0,
                first_delta.1 + from_first_to_second.1 - second_delta.1,
            );
        }
    }

    fn process_between(&mut self) {
        let mut betweens = std::mem::take(&mut self.unprocessed_between);
        loop {
            let before = betweens.len();
            betweens.retain(|(midpoint, first, second)| {
                let (
                    (midpoint_root, midpoint_delta),
                    (first_root, first_delta),
                    (second_root, second_delta),
                ) = (self.root(midpoint), self.root(first), self.root(second));

                fn apply_between(
                    midpoint_root: usize,
                    midpoint_delta: (isize, isize),
                    ingroup_delta: (isize, isize),
                    other_root: usize,
                    other_delta: (isize, isize),
                    parents: &mut [usize],
                    parents_delta: &mut [(isize, isize)],
                ) {
                    parents[other_root] = midpoint_root;
                    parents_delta[other_root] = (
                        2 * midpoint_delta.0 - ingroup_delta.0 - other_delta.0,
                        2 * midpoint_delta.1 - ingroup_delta.1 - other_delta.1,
                    );
                }

                if midpoint_root == first_root && midpoint_root == second_root {
                    false
                } else if midpoint_root == first_root {
                    apply_between(
                        midpoint_root,
                        midpoint_delta,
                        first_delta,
                        second_root,
                        second_delta,
                        &mut self.parents,
                        &mut self.parents_delta,
                    );
                    false
                } else if midpoint_root == second_root {
                    apply_between(
                        midpoint_root,
                        midpoint_delta,
                        second_delta,
                        first_root,
                        first_delta,
                        &mut self.parents,
                        &mut self.parents_delta,
                    );
                    false
                } else if first_root == second_root {
                    let dt = (
                        (second_delta.0 - first_delta.0) / 2,
                        (second_delta.1 - first_delta.1) / 2,
                    );
                    let midpoint_root_delta_to_new_root = (
                        first_delta.0 + dt.0 - midpoint_delta.0,
                        first_delta.1 + dt.1 - midpoint_delta.1,
                    );
                    self.parents[midpoint_root] = first_root;
                    self.parents_delta[midpoint_root] = midpoint_root_delta_to_new_root;
                    false
                } else {
                    true
                }
            });

            if before == betweens.len() {
                break;
            }
        }
        println!(
            "Finished processing betweens. Left unprocessed: {}",
            betweens.len()
        );
        // Keep what the union-find couldn't resolve: the Gaussian elimination needs it.
        self.unprocessed_between = betweens;
    }

    fn process_offset(&mut self) {
        while let Some((destination, x, y, source)) = self.unprocessed_offsets.pop() {
            self.merge(source, destination, (x, y));
        }
    }
}

fn part1(input: &str) -> String {
    let position_descriptions = parse_input(input);
    let mut item_locator = ItemLocator::new(position_descriptions);
    let (first, second) = item_locator.find("SHOVEL");

    format!("{first},{second}")
}

fn part2(input: &str) -> String {
    let position_descriptions = parse_input(input);
    let mut item_locator = ItemLocator::new(position_descriptions);
    let (first, second) = item_locator
        .locate_with_elimination("X")
        .expect("X is not determined by the input");

    format!("{first},{second}")
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp: 10185,13797", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (input): {}", part2(input));
}
