#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Conditional {
    Always,
    GreaterThan(isize),
    LessThan(isize),
    Never,
}

impl Conditional {
    fn is_true(&self, value: isize) -> bool {
        match self {
            Conditional::Always => true,
            Conditional::GreaterThan(comp) => value > *comp,
            Conditional::LessThan(comp) => value < *comp,
            Conditional::Never => false,
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Conditional::Always => Conditional::Never,
            Conditional::GreaterThan(lower_bound) => Conditional::LessThan(*lower_bound + 1),
            Conditional::LessThan(upper_bound) => Conditional::GreaterThan(*upper_bound - 1),
            Conditional::Never => Conditional::Always,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Sum(isize),
    Diff(isize),
}

impl Operation {
    fn apply(&self, value: isize) -> isize {
        match self {
            Operation::Sum(addend) => value + *addend,
            Operation::Diff(minuend) => *minuend - value,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Instruction(Operation, Conditional);
impl Instruction {
    fn op(&self) -> Operation {
        self.0
    }
    fn cond(&self) -> Conditional {
        self.1
    }
    fn execute(&self, acc: isize) -> isize {
        if self.cond().is_true(acc) {
            self.op().apply(acc)
        } else {
            acc
        }
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let prefixless = value.strip_prefix("acc = ").unwrap();
        fn parse_op(op: &str) -> Operation {
            if let Some((_, addend)) = op.split_once(" + ") {
                Operation::Sum(
                    addend
                        .parse::<isize>()
                        .expect("The number is guaranteed in input"),
                )
            } else {
                let (minuend, _) = op
                    .split_once(" - ")
                    .expect("Either + or - guaranteed in the input");
                Operation::Diff(
                    minuend
                        .parse::<isize>()
                        .expect("The number is guaranteed in input"),
                )
            }
        }
        fn parse_cond(cond: &str) -> Conditional {
            if let Some((_, comp)) = cond.split_once(" > ") {
                Conditional::GreaterThan(comp.parse::<isize>().expect("Number is guaranteed"))
            } else {
                let (_, comp) = cond.split_once(" < ").expect("> or < guaranteed in input");
                Conditional::LessThan(comp.parse::<isize>().expect("Number guaranteed in input"))
            }
        }
        if let Some((op, cond)) = prefixless.split_once(" if ") {
            Instruction(parse_op(op), parse_cond(cond))
        } else {
            Instruction(parse_op(prefixless), Conditional::Always)
        }
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::from).collect()
}

fn execute_instructions(acc: isize, instructions: &[Instruction]) -> isize {
    instructions
        .iter()
        .fold(acc, |acc, instruction| instruction.execute(acc))
}

const SEED_PART1: isize = 2026;
fn part1(input: &str) -> isize {
    let instructions = parse_input(input);
    execute_instructions(SEED_PART1, &instructions)
}

// PART 2 -------------
// accN = accP + K
// accP = accN - K
//
// accN = K - accP
// accP = K - accN

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    low: isize,
    high: isize,
}

impl Interval {
    fn new(low: isize, high: isize) -> Self {
        Self { low, high }
    }
    fn reverse_op(&mut self, op: Operation) {
        match op {
            Operation::Sum(addend) => {
                self.low -= addend;
                self.high -= addend;
            }
            Operation::Diff(minuend) => {
                let prev = self.low;
                self.low = minuend - self.high + 1;
                self.high = minuend - (prev - 1);
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.low >= self.high
    }
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.retain(|i| !i.is_empty());
    intervals.sort_unstable();
    let mut new_intervals: Vec<Interval> = Vec::new();
    for current in intervals {
        match new_intervals.last_mut() {
            Some(i) if i.high >= current.low => i.high = i.high.max(current.high),
            _ => new_intervals.push(current),
        }
    }
    new_intervals
}

fn filter_on_conditional(intervals: &[Interval], cond: Conditional) -> Vec<Interval> {
    intervals
        .iter()
        .filter_map(|&i| match cond {
            Conditional::Always => Some(i),
            Conditional::GreaterThan(lower_bound) => {
                if lower_bound >= i.high - 1 {
                    None
                } else if lower_bound < i.low {
                    Some(i)
                } else {
                    // Inside
                    Some(Interval::new(lower_bound + 1, i.high))
                }
            }
            Conditional::LessThan(upper_bound) => {
                if upper_bound >= i.high {
                    Some(i)
                } else if upper_bound <= i.low {
                    None
                } else {
                    // Inside
                    Some(Interval::new(i.low, upper_bound))
                }
            }
            Conditional::Never => None,
        })
        .collect()
}

fn find_possible_values(mut possible: Vec<Interval>, instruction: Instruction) -> Vec<Interval> {
    let mut result = filter_on_conditional(&possible, instruction.cond().opposite());
    possible
        .iter_mut()
        .for_each(|i| i.reverse_op(instruction.op()));
    result.extend(filter_on_conditional(&possible, instruction.cond()));
    merge_intervals(result)
}

fn part2(input: &str) -> usize {
    parse_input(input)
        .into_iter()
        .rev()
        .fold(
            vec![Interval::new(SEED_PART1, SEED_PART1 + 1)],
            find_possible_values,
        )
        .into_iter()
        .map(|interval| (interval.high - interval.low) as usize)
        .sum::<usize>()
}

fn main() {
    let test = include_str!("../test");
    let input = include_str!("../input");

    println!("Part 1 (test): {} exp 3545", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (test): {} exp 40", part2(test));
    println!("Part 2 (input): {}", part2(input));
}
