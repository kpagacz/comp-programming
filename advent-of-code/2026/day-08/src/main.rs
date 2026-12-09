fn parse_input(input: &str) -> (&str, usize, usize) {
    let lines = input.lines().collect::<Vec<_>>();
    let (seed_line, start_line, length_line) = (lines[0], lines[1], lines[2]);

    (
        seed_line.strip_prefix("Seed: ").unwrap(),
        start_line
            .strip_prefix("Password start: ")
            .unwrap()
            .parse::<usize>()
            .unwrap(),
        length_line
            .strip_prefix("Password length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap(),
    )
}

fn simulate(seed: &str, until: usize) -> String {
    let mut answer = seed.to_string();

    let mut it = 0;
    while answer.len() < until {
        let new = &answer[it..it + it + 1];
        let reversed: String = new.chars().rev().collect();
        answer.push_str(&reversed);
        it += 1;
    }

    answer
}

// at semantics is not the index, but the at-th element
fn find_letter(seed: &str, at: usize) -> char {
    if at <= seed.len() {
        return seed.chars().nth(at - 1).unwrap();
    }

    let smallest_n = || {
        let seed_length = seed.len();

        let (mut left, mut right) = (0usize, 100_000_000);
        while left < right {
            let mid = left + (right - left) / 2;
            let pass_length = seed_length + (mid * (mid + 1)) / 2;
            if pass_length >= at {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left
    };
    let size_after_steps = |steps: usize| seed.len() + (steps * (steps + 1)) / 2;

    let step = smallest_n();
    let from_end = size_after_steps(step) - at;

    find_letter(seed, step + from_end)
}

fn find_password(seed: &str, start: usize, length: usize) -> String {
    (start..start + length)
        .map(|pos| find_letter(seed, pos))
        .collect::<String>()
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse_input(input);

    find_password(seed, start, length)
}

fn part2(input: &str) -> String {
    const MAGIC_NUMBER: usize = 100000000000000;
    let (seed, start, length) = parse_input(input);

    find_password(seed, start + MAGIC_NUMBER, length)
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp dceacbed", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (test): {} exp edebcaac", part2(test));
    println!("Part 2 (input): {}", part2(input));
}
