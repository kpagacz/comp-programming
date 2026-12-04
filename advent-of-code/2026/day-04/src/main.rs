// https://adventofcode.com/2026/day/4
fn parse_input(input: &str) -> Vec<&str> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

fn is_instruction_length_possible(barcode: &str, instruction_length: usize) -> bool {
    let mut pattern = vec!['?'; instruction_length];
    for (pos, c) in barcode.chars().enumerate() {
        let slot = &mut pattern[pos % instruction_length];
        match (c, *slot) {
            ('?', _) => {}
            (_, '?') => *slot = c,
            (c, s) if c != s => return false,
            _ => {}
        }
    }
    true
}

fn find_instruction_length(barcode: &str) -> usize {
    (1..=barcode.chars().count())
        .find(|&instruction_length| is_instruction_length_possible(barcode, instruction_length))
        .expect("Whole barcode should always be possible to print by looping its entirety")
}

fn part1(input: &str) -> usize {
    parse_input(input)
        .into_iter()
        .map(find_instruction_length)
        .sum()
}

fn part2(input: &str) -> usize {
    let whole_barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    find_instruction_length(&whole_barcode)
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp: 16", part1(test));
    println!("Part 1 (input): {}", part1(input));

    let test2 = include_str!("../test2");
    println!("Part 2 (test2): {} exp: 16", part2(test2));
    println!("Part 2 (input): {}", part2(input));
}
