// https://adventofcode.com/2026/day/1

fn solve(input: &str, most_frequent: bool) -> usize {
    use std::collections::HashMap;
    let mut freqs: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|line| {
        let id = line.parse::<usize>().expect("The ids are correct numbers");
        *freqs.entry(id).or_default() += 1;
    });
    let mut entries: Vec<_> = freqs.into_iter().collect();
    entries.sort_unstable_by(|a, b| {
        if most_frequent {
            b.1.cmp(&a.1)
        } else {
            a.1.cmp(&b.1)
        }
    });
    entries.into_iter().take(3).map(|(key, _)| key).product()
}

fn part1(input: &str) -> usize {
    solve(input, true)
}

fn part2(input: &str) -> usize {
    solve(input, false)
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");
    println!("PART 1 (test): {}", part1(test));
    println!("PART 1 (input): {}", part1(input));
    println!("PART 2 (test): {}", part2(test));
    println!("PART 2 (input): {}", part2(input));
}
