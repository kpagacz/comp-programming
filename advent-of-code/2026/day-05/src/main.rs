#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Append(usize),
    Backspace,
    Oct,
    Replace(usize, usize),
    Multiply(usize),
    Divide(usize),
    Noop,
}

#[derive(Debug, Clone)]
struct FancyMicrowave {
    pub value: usize,
}

impl FancyMicrowave {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn with(value: usize) -> Self {
        Self { value }
    }

    pub fn execute(&mut self, instructions: &[Instruction]) {
        instructions
            .iter()
            .for_each(|&instruction| self.execute_one(instruction));
    }

    fn execute_one(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::Append(digit) => self.value = self.value * 10 + digit,
            Instruction::Backspace => self.value /= 10,
            Instruction::Oct => {
                self.value = format!("{:o}", self.value)
                    .parse::<usize>()
                    .expect("It's still a valid number");
            }
            Instruction::Replace(pattern, digit) => {
                let current = format!("{}", self.value);
                let current = current.replace(
                    (b'0' + pattern as u8) as char,
                    &((b'0' + digit as u8) as char).to_string(),
                );
                self.value = current.parse::<usize>().expect("Still a number");
            }
            Instruction::Multiply(factor) => self.value *= factor,
            Instruction::Divide(divisor) => self.value /= divisor,
            Instruction::Noop => {}
        }
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .split_whitespace()
        .map(|instruction| match instruction.as_bytes() {
            [b'[', b'*', inner @ b'0'..=b'9', b']'] => {
                Instruction::Multiply((*inner - b'0') as usize)
            }
            [b'[', b'/', inner @ b'0'..=b'9', b']'] => {
                Instruction::Divide((*inner - b'0') as usize)
            }
            b"[oct]" => Instruction::Oct,
            b"[bksp]" => Instruction::Backspace,
            [b'[', a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9', b']'] => {
                Instruction::Replace((*a - b'0') as usize, (*b - b'0') as usize)
            }
            [b'[', inner @ b'0'..=b'9', b']'] => Instruction::Append((*inner - b'0') as usize),
            _ => panic!("Button not recognized"),
        })
        .collect()
}

fn get_instruction_sequence(
    mut sequence_pos: usize,
    instruction_set: &[Instruction],
    instruction_count: usize,
) -> Vec<Instruction> {
    let base = instruction_set.len();
    let mut sequence = Vec::new();
    for _ in 0..instruction_count {
        sequence.push(instruction_set[sequence_pos % base]);
        sequence_pos /= base;
    }
    sequence
}

fn part1(input: &str) -> usize {
    let mut buttons = parse_input(input);
    buttons.push(Instruction::Noop);
    let button_count = buttons.len();
    let base = button_count;
    let presses_limit = 3usize;
    let possible_sequences = base.pow(presses_limit as u32);

    use std::collections::HashSet;
    let mut possible_values = HashSet::new();
    for sequence in 0..possible_sequences {
        let mut microwave = FancyMicrowave::new();
        let instructions = get_instruction_sequence(sequence, &buttons, presses_limit);
        microwave.execute(&instructions);
        possible_values.insert(microwave.value);
    }

    possible_values.into_iter().sum()
}

fn part2(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut seen = [false; 10000];

    fn rec(possible_instructions: &[Instruction], seen: &mut [bool], current: usize) {
        if seen[current] {
            return;
        }
        seen[current] = true;

        possible_instructions.iter().for_each(|instruction| {
            let mut microwave = FancyMicrowave::with(current);
            microwave.execute(&[*instruction]);
            if microwave.value < 10000 {
                rec(possible_instructions, seen, microwave.value);
            }
        });
    }

    rec(&buttons, &mut seen, 0);

    seen.into_iter()
        .enumerate()
        .filter_map(|(pos, seen)| if seen { Some(pos) } else { None })
        .sum()
}

fn main() {
    let input = include_str!("../input");
    let test = include_str!("../test");

    println!("Part 1 (test): {} exp 4268", part1(test));
    println!("Part 1 (input): {}", part1(input));

    println!("Part 2 (test): {} exp 35332647", part2(test));
    println!("Part 2 (input): {}", part2(input));
}
