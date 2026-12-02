use std::collections::BTreeMap;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = total_distance(INPUT.trim());
    eprintln!("{part1}");
    assert_eq!(3397, part1);

    let part2 = max_distance(INPUT.trim());
    eprintln!("{part2}");
    assert_eq!(5515, part2);
}

fn total_distance(arg: &str) -> u64 {
    let mut current = Color::Red;
    let mut distance = 0;
    for c in arg.chars() {
        let next = Color::from_char(c).unwrap();
        let steps = current.steps_to(next);
        // eprintln!("{current:?} -> {next:?} = {steps}");
        distance += u64::from(steps);
        current = next;
    }
    distance
}

fn max_distance(arg: &str) -> u64 {
    use Color::*;

    let mut colors = BTreeMap::new();
    for c in arg.chars() {
        let color = Color::from_char(c).unwrap();
        *colors.entry(color).or_insert(0u64) += 1;
    }

    // eprintln!("{colors:?}");

    let mut current = Red;
    let mut distance = 0;

    for next_color in [Red, Violet, Blue, Green, Yellow, Orange] {
        if let Some(&count) = colors.get(&next_color) {
            let transition_steps = current.steps_to(next_color);
            let full_cycle_steps = u64::from(Color::N) * (count - 1);

            // eprintln!("{distance} += {transition_steps} + {full_cycle_steps}");

            distance += u64::from(transition_steps) + full_cycle_steps;

            current = next_color;
        }
    }

    distance
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const N: u8 = 6;

    fn from_char(c: char) -> Option<Self> {
        use Color::*;

        Some(match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => return None,
        })
    }

    fn index(self) -> u8 {
        use Color::*;

        match self {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        }
    }

    fn steps_to(self, other: Color) -> u8 {
        let s = self.index();
        let e = other.index();

        let steps = (Self::N + e - s) % Self::N;
        if steps == 0 { Self::N } else { steps }
    }
}

#[cfg(test)]
mod test {
    use super::{max_distance, total_distance};

    #[test]
    fn part1_example_a() {
        assert_eq!(total_distance("obbvb"), 16);
    }

    #[test]
    fn part1_example_b() {
        assert_eq!(total_distance("roygbv"), 11);
    }

    #[test]
    fn part1_example_c() {
        assert_eq!(total_distance("vbgyor"), 30);
    }

    #[test]
    fn part1_example_d() {
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn part2_example_a() {
        assert_eq!(max_distance("rybryb"), 32); // rrbbyy
    }

    #[test]
    fn part2_example_b() {
        assert_eq!(max_distance("vrvbvg"), 33); // rvvvbg
    }

    #[test]
    fn part2_example_c() {
        assert_eq!(max_distance("groovyyoyo"), 55);
    }

    #[test]
    fn part2_example_d() {
        assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
    }
}
