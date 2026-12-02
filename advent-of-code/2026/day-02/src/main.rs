// https://adventofcode.com/2026/day/2

use std::ops::{Add, Rem, Sub};

fn parse_input(input: &str) -> Vec<usize> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Not a waypoint: {c}"),
        })
        .collect()
}

const CYCLE: usize = 6;
fn forward_distance<T>(from: T, to: T) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Rem<Output = T> + From<u8>,
{
    let one = T::from(1);
    let cycle = T::from(CYCLE as u8);
    (to + cycle - from - one) % cycle + one
}

fn part1(input: &str) -> usize {
    let waypoints = parse_input(input);

    waypoints
        .into_iter()
        .fold((0, 0), |(position, total), waypoint| {
            (waypoint, total + forward_distance(position, waypoint))
        })
        .1
}

fn part2(input: &str) -> usize {
    let waypoints = parse_input(input);
    let count = waypoints.len();
    let mut counts = [0; CYCLE];
    for waypoint in waypoints {
        counts[waypoint] += 1;
    }

    let min_waypoint = (1..CYCLE)
        .find(|waypoint| counts[*waypoint] > 0)
        .unwrap_or(CYCLE);

    // The total distance is 6 * waypoints minus
    // the sum of the differences between
    // different waypoints, i.e.
    // 6 - c1
    // c1 - c2
    // c2 - c3
    // ...
    // c4 - c5
    // When added together, the middle cs cancel out
    // and only 6 - c_last is left where c_last is
    // the colours with the lowest waypoint number.
    count * CYCLE + min_waypoint - CYCLE
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {}", part1(test));
    println!("Part 1 (input): {}", part1(input));
    println!("Part 2 (test): {}", part2(test));
    println!("Part 2 (input): {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("roygbvroygbvroygbv"), 23);
    }

    #[test]
    fn part1_same_colour_is_full_lap() {
        assert_eq!(part1("oo"), 7);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part2_all_red() {
        assert_eq!(part2("rrr"), 18);
    }
}
