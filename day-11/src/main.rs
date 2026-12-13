use itertools::Itertools;
use std::collections::BTreeSet;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = find_location(INPUT, 2026);
    eprintln!("{part1}");
    assert_eq!(15492093, part1);

    let part2 = go_backwards(INPUT, 2026);
    eprintln!("{part2}");
    assert_eq!(199818374450364, part2);
}

type Accumulator = i64;
type Range = [i64; 2];

#[derive(Debug, Copy, Clone)]
enum Operation {
    Add(Accumulator),
    Sub(Accumulator),
}

impl Operation {
    fn eval_forward(self, x: Accumulator) -> Accumulator {
        match self {
            Operation::Add(v) => v + x,
            Operation::Sub(v) => v - x,
        }
    }

    fn eval_backward(self, x: Accumulator) -> Accumulator {
        match self {
            Operation::Add(v) => x - v,
            Operation::Sub(v) => v - x,
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Condition {
    Gt(Accumulator),
    Lt(Accumulator),
}

impl Condition {
    fn eval(self, x: Accumulator) -> bool {
        match self {
            Condition::Gt(v) => x > v,
            Condition::Lt(v) => x < v,
        }
    }

    fn eval_range_neg(self, range: Range) -> Option<Range> {
        let z = range.map(|x| self.eval(x));
        let [a, b] = range;

        match (z, self) {
            ([false, false], _) => Some(range),

            ([true, true], _) => None,

            (_, Condition::Gt(v)) => Some([a, v]),

            (_, Condition::Lt(v)) => Some([v, b]),
        }
    }

    fn eval_range_pos(self, range: Range) -> Option<Range> {
        let z = range.map(|x| self.eval(x));
        let [a, b] = range;

        match (z, self) {
            ([true, true], _) => Some(range),

            ([false, false], _) => None,

            (_, Condition::Gt(v)) => Some([v + 1, b]),

            (_, Condition::Lt(v)) => Some([a, v - 1]),
        }
    }
}

#[derive(Copy, Clone)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl std::fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc = {:?} if {:?}", self.operation, self.condition)
    }
}

fn find_location(program: &str, item_number: Accumulator) -> Accumulator {
    let program = parse_program(program);

    program.iter().fold(item_number, |acc, instruction| {
        let active = match instruction.condition {
            Some(Condition::Gt(v)) => acc > v,
            Some(Condition::Lt(v)) => acc < v,
            None => true,
        };

        if !active {
            return acc;
        }

        instruction.operation.eval_forward(acc)
    })
}

fn go_backwards(program: &str, item_number: Accumulator) -> usize {
    let program = parse_program(program);
    let mut current = BTreeSet::from_iter([[item_number, item_number]]);
    let mut next = BTreeSet::new();

    for instruction in program.into_iter().rev() {
        // eprintln!("{:?}", current);
        // eprintln!("{instruction:?}");

        match instruction.condition {
            Some(cond) => {
                for &c in &current {
                    // Assume the condition is false
                    let prev = c;

                    // Find the range portion (if any) where the
                    // condition is negative.
                    if let Some(prev) = cond.eval_range_neg(prev) {
                        // eprintln!("Assuming negative: {prev:?}");
                        next.insert(prev);
                    }

                    // Assume the condition is  true
                    let mut prev = c.map(|c| instruction.operation.eval_backward(c));
                    prev.sort_unstable();

                    // Find the range portion (if any) where the
                    // condition is positive.
                    if let Some(prev) = cond.eval_range_pos(prev) {
                        // eprintln!("Assuming positive: {prev:?}");
                        next.insert(prev);
                    }
                }
            }

            None => {
                for &c in &current {
                    let mut prev = c.map(|c| instruction.operation.eval_backward(c));
                    prev.sort_unstable();
                    next.insert(prev);
                }
            }
        };

        // combine sequential runs
        current.clear();
        current.extend(next.iter().copied().coalesce(|a, b| {
            // eprintln!("{a:?}, {b:?}...");
            let [a0, a1] = a;
            let [b0, b1] = b;

            if (b0..=b1).contains(&(a1 + 1)) {
                let c = [a0, b1];
                // eprintln!("... {c:?}");
                Ok(c)
            } else {
                Err((a, b))
            }
        }));
        next.clear();
    }
    // eprintln!("{current:?}");

    current
        .into_iter()
        .map(|[a, b]| usize::try_from(b - a + 1).unwrap())
        .sum()
}

fn parse_program(program: &str) -> Vec<Instruction> {
    program
        .lines()
        .map(|line| {
            let line = line.split_ascii_whitespace().collect::<Vec<_>>();
            let a = &line[2..5];
            let b = line.get(6..9);

            let operation = match a {
                [_, "+", val] => Operation::Add(val.parse().unwrap()),
                [val, "-", _] => Operation::Sub(val.parse().unwrap()),
                _ => panic!("malformed operation"),
            };

            let condition = b.map(|b| match b {
                [_, "<", val] => Condition::Lt(val.parse().unwrap()),
                [_, ">", val] => Condition::Gt(val.parse().unwrap()),
                _ => panic!("malformed condition"),
            });

            Instruction {
                operation,
                condition,
            }
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        assert_eq!(3545, find_location(EXAMPLE, 2026));
    }

    #[test]
    fn part2() {
        assert_eq!(40, go_backwards(EXAMPLE, 2026));
    }
}
