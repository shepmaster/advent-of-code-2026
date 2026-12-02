const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = total_distance(INPUT.trim());
    eprintln!("{part1}");
    assert_eq!(3397, part1);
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

#[derive(Debug, Copy, Clone)]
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
    use super::total_distance;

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
}
