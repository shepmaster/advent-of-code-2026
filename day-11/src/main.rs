const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = find_location(INPUT, 2026);
    eprintln!("{part1}");
    assert_eq!(15492093, part1);
}

type Accumulator = i64;

#[derive(Debug)]
enum Operation {
    Add(Accumulator),
    Sub(Accumulator),
}

#[derive(Debug)]
enum Condition {
    Gt(Accumulator),
    Lt(Accumulator),
}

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
    let program = program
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
        .collect::<Vec<_>>();

    program.iter().fold(item_number, |acc, instruction| {
        let active = match instruction.condition {
            Some(Condition::Gt(v)) => acc > v,
            Some(Condition::Lt(v)) => acc < v,
            None => true,
        };

        if !active {
            return acc;
        }

        match instruction.operation {
            Operation::Add(v) => v + acc,
            Operation::Sub(v) => v - acc,
        }
    })
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        assert_eq!(3545, find_location(EXAMPLE, 2026));
    }
}
