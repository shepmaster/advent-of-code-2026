use std::{collections::BTreeSet, iter, mem, str::FromStr};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = sum_of_distinct_button_presses(INPUT, 3);
    eprintln!("{part1}");
    assert_eq!(18827, part1);

    let part2 = sum_of_all_distinct_button_presses(INPUT);
    eprintln!("{part2}");
    assert_eq!(40752998, part2);
}

#[derive(Debug, Copy, Clone)]
enum Operation {
    Button(u64),
    Multiply(u64),
    Divide(u64),
    Transform(u64, u64),
    Octal,
    Backspace,
}

impl FromStr for Operation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Operation::*;

        let s = s.strip_circumfix("[", "]").ok_or(())?;

        if let Some(s) = s.strip_prefix("*") {
            return s.parse().map(Multiply).map_err(drop);
        }

        if let Some(s) = s.strip_prefix("/") {
            return s.parse().map(Divide).map_err(drop);
        }

        if let Some((f, t)) = s.split_once("->") {
            let f = f.parse().map_err(drop)?;
            let t = t.parse().map_err(drop)?;
            return Ok(Transform(f, t));
        }

        if s == "bksp" {
            return Ok(Backspace);
        }

        if s == "oct" {
            return Ok(Octal);
        }

        s.parse().map(Button).map_err(drop)
    }
}

impl Operation {
    fn apply(self, value: u64) -> u64 {
        use Operation::*;

        match self {
            Button(n) => value * 10 + n,
            Multiply(n) => value * n,
            Divide(n) => value / n,
            Transform(a, b) => digits_in_base(value, 10).fold(0, |acc, (v, p)| {
                let z = if v == a { b } else { v };
                acc + 10u64.pow(p) * z
            }),
            Octal => digits_in_base(value, 8).fold(0, |acc, (v, p)| acc + 10u64.pow(p) * v),
            Backspace => value / 10,
        }
    }
}

fn digits_in_base(mut v: u64, base: u64) -> impl Iterator<Item = (u64, u32)> {
    let mut next_power = 0;
    iter::from_fn(move || {
        if v == 0 && next_power > 0 {
            return None;
        }
        let r = v % base;
        v /= base;
        let power = next_power;
        next_power += 1;
        Some((r, power))
    })
}

fn sum_of_distinct_button_presses(buttons: &str, n_presses: usize) -> u64 {
    let buttons = parse_buttons(buttons);

    let mut visited = BTreeSet::from_iter([0]);
    let mut next_visited = BTreeSet::new();

    for _ in 0..n_presses {
        next_visited.extend(visited.iter().flat_map(|&start| {
            buttons.iter().map(move |b| {
                let makes = b.apply(start);
                // eprintln!("{start} -> {b:?} => {makes}");
                makes
            })
        }));

        mem::swap(&mut visited, &mut next_visited);
        next_visited.clear();
    }

    // eprintln!("{visited:?}");

    visited.iter().sum()
}

fn sum_of_all_distinct_button_presses(buttons: &str) -> u64 {
    let buttons = parse_buttons(buttons);

    let mut visited = BTreeSet::from_iter([0]);
    let mut next_visited = BTreeSet::new();

    loop {
        next_visited.extend(visited.iter().flat_map(|&start| {
            buttons
                .iter()
                .map(move |b| {
                    let makes = b.apply(start);
                    // eprintln!("{start} -> {b:?} => {makes}");
                    makes
                })
                .filter(|&v| v <= 9999)
        }));

        if visited.len() == next_visited.len() {
            break;
        }

        mem::swap(&mut visited, &mut next_visited);
        next_visited.clear();
    }

    // eprintln!("{visited:?}");

    visited.iter().sum()
}

fn parse_buttons(buttons: &str) -> Vec<Operation> {
    buttons
        .split(" ")
        .map(Operation::from_str)
        .collect::<Result<_, _>>()
        .unwrap()
}

#[cfg(test)]
mod test {
    use std::assert_matches;

    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part_1() {
        assert_eq!(4268, sum_of_distinct_button_presses(EXAMPLE, 3));
    }

    #[test]
    fn operation_button() {
        let b: Operation = "[3]".parse().unwrap();
        assert_matches!(b, Operation::Button(3));

        assert_eq!(3, b.apply(0));
        assert_eq!(33, b.apply(3));
    }

    #[test]
    fn operation_multiply() {
        let b: Operation = "[*11]".parse().unwrap();
        assert_matches!(b, Operation::Multiply(11));

        assert_eq!(0, b.apply(0));
        assert_eq!(1353, b.apply(123));
    }

    #[test]
    fn operation_divide() {
        let b: Operation = "[/7]".parse().unwrap();
        assert_matches!(b, Operation::Divide(7));

        assert_eq!(16, b.apply(118));
        assert_eq!(2, b.apply(16));
    }

    #[test]
    fn operation_transform() {
        let b: Operation = "[1->8]".parse().unwrap();
        assert_matches!(b, Operation::Transform(1, 8));
        assert_eq!(808, b.apply(101));

        let b: Operation = "[0->8]".parse().unwrap();
        assert_matches!(b, Operation::Transform(0, 8));
        assert_eq!(8, b.apply(0));
    }

    #[test]
    fn operation_octal() {
        let b: Operation = "[oct]".parse().unwrap();
        assert_matches!(b, Operation::Octal);

        assert_eq!(173, b.apply(123));
        assert_eq!(255, b.apply(173));
    }

    #[test]
    fn operation_backspace() {
        let b: Operation = "[bksp]".parse().unwrap();
        assert_matches!(b, Operation::Backspace);

        assert_eq!(2, b.apply(26));
        assert_eq!(0, b.apply(2));
    }

    #[test]
    fn part_2() {
        assert_eq!(35332647, sum_of_all_distinct_button_presses(EXAMPLE));
    }
}
