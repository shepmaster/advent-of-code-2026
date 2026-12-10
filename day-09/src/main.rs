#![feature(try_blocks)]

use std::{collections::BTreeMap, fmt, str::FromStr};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let mut part1: Trace = INPUT.parse().unwrap();
    part1.complete();
    let part1 = part1.time();
    eprintln!("{part1}");
    assert_eq!(8091056495, part1);
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Tile {
    Obstruction,
    Damage,
    Vertical,
    Horizontal,
    SouthAndEast,
    SouthAndWest,
    NorthAndEast,
    NorthAndWest,
}

impl Tile {
    fn is_damage(self) -> bool {
        matches!(self, Tile::Damage)
    }

    fn time(self) -> usize {
        use Tile::*;

        match self {
            Obstruction => 0,
            Damage => 0,
            Vertical => 2,
            Horizontal => 3,
            SouthAndEast => 5,
            SouthAndWest => 7,
            NorthAndEast => 11,
            NorthAndWest => 13,
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Tile::*;

        let c = match self {
            Obstruction => "#",
            Damage => ".",
            Vertical => "|",
            Horizontal => "-",
            SouthAndEast => "F",
            SouthAndWest => "7",
            NorthAndEast => "L",
            NorthAndWest => "J",
        };

        c.fmt(f)
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Tile::*;

        let t = match value {
            '#' => Obstruction,
            '.' => Damage,
            '|' => Vertical,
            '-' => Horizontal,
            'F' => SouthAndEast,
            '7' => SouthAndWest,
            'L' => NorthAndEast,
            'J' => NorthAndWest,
            _ => return Err(()),
        };

        Ok(t)
    }
}

#[derive(Debug)]
struct Trace(BTreeMap<[usize; 2], Tile>);

impl FromStr for Trace {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = BTreeMap::new();

        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let t = c.try_into().unwrap();
                map.insert([x, y], t);
            }
        }

        Ok(Self(map))
    }
}

impl Trace {
    fn complete(&mut self) {
        loop {
            let n_start = self.n_undamaged();
            self.complete_one();
            let n_end = self.n_undamaged();

            // eprintln!("{n_start} => {n_end}");
            if n_start == n_end {
                break;
            }
        }
    }

    fn complete_one(&mut self) {
        let mut additions = BTreeMap::new();

        for (&c, t) in &self.0 {
            if !t.is_damage() {
                continue;
            }

            let u = try { [c[0], c[1].checked_sub(1)?] };
            let r = try { [c[0].checked_add(1)?, c[1]] };
            let d = try { [c[0], c[1].checked_add(1)?] };
            let l = try { [c[0].checked_sub(1)?, c[1]] };

            let [u, r, d, l] = [u, r, d, l].map(|c| c.and_then(|c| self.0.get(&c)));

            #[derive(Debug, Copy, Clone)]
            enum Choice {
                No,
                Maybe,
                Yes,
            }

            use Choice::{Maybe as M, No as N, Yes as Y, *};
            use Tile as T;

            let u = match u {
                None | Some(T::Obstruction) => No,

                Some(T::Damage) => Maybe,

                Some(T::Vertical | T::SouthAndEast | T::SouthAndWest) => Yes,

                Some(T::Horizontal | T::NorthAndEast | T::NorthAndWest) => No,
            };

            let r = match r {
                None | Some(T::Obstruction) => No,

                Some(T::Damage) => Maybe,

                Some(T::Vertical | T::NorthAndEast | T::SouthAndEast) => No,

                Some(T::Horizontal | T::NorthAndWest | T::SouthAndWest) => Yes,
            };

            let d = match d {
                None | Some(T::Obstruction) => No,

                Some(T::Damage) => Maybe,

                Some(T::Vertical | T::NorthAndEast | T::NorthAndWest) => Yes,

                Some(T::Horizontal | T::SouthAndEast | T::SouthAndWest) => No,
            };

            let l = match l {
                None | Some(T::Obstruction) => No,

                Some(T::Damage) => Maybe,

                Some(T::Vertical | T::NorthAndWest | T::SouthAndWest) => No,

                Some(T::Horizontal | T::NorthAndEast | T::SouthAndEast) => Yes,
            };

            let t = match [u, r, d, l] {
                [N, N, N, N] => unreachable!(),
                [N, N, N, _] => unreachable!(),
                [N, N, _, N] => unreachable!(),
                [N, _, N, N] => unreachable!(),
                [_, N, N, N] => unreachable!(),

                [_, _, Y, Y] => T::SouthAndWest,
                [_, Y, _, Y] => T::Horizontal,
                [Y, _, _, Y] => T::NorthAndWest,
                [_, Y, Y, _] => T::SouthAndEast,
                [Y, _, Y, _] => T::Vertical,
                [Y, Y, _, _] => T::NorthAndEast,

                [_, _, N, N] => T::NorthAndEast,
                [_, N, _, N] => T::Vertical,
                [N, _, _, N] => T::SouthAndEast,
                [_, N, N, _] => T::NorthAndWest,
                [N, _, N, _] => T::Horizontal,
                [N, N, _, _] => T::SouthAndWest,

                [M, M, M, M] => continue,
                [M, M, M, _] => continue,
                [M, M, _, M] => continue,
                [M, _, M, M] => continue,
                [_, M, M, M] => continue,

                [_, _, _, N] => continue,
                [_, _, N, _] => continue,
                [_, N, _, _] => continue,
                [N, _, _, _] => continue,
            };

            additions.insert(c, t);
        }

        self.0.extend(additions);
    }

    fn time(&self) -> usize {
        self.0
            .iter()
            .map(|([x, y], t)| {
                let factor = 1 + (y) + (x * 1000);
                t.time() * factor
            })
            .sum()
    }

    fn n_undamaged(&self) -> usize {
        self.0.values().filter(|t| !t.is_damage()).count()
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let &[max_x, max_y] = self.0.keys().next_back().unwrap();

        for y in 0..=max_y {
            for x in 0..=max_x {
                let t = self.0.get(&[x, y]).unwrap();
                t.fmt(f)?;
            }
            f.write_str("\n")?;
        }

        Ok(())
    }
}

impl PartialEq for Trace {
    fn eq(&self, other: &Self) -> bool {
        self.0.iter().eq(other.0.iter())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE1: &str = include_str!("../example-01.txt");
    const EXAMPLE1_COMPLETE: &str = include_str!("../example-01-complete.txt");

    const EXAMPLE2_COMPLETE: &str = include_str!("../example-02-complete.txt");

    const EXAMPLE3: &str = include_str!("../example-03.txt");
    const EXAMPLE3_COMPLETE: &str = include_str!("../example-03-complete.txt");

    #[test]
    fn part1_example1() {
        let mut trace: Trace = EXAMPLE1.parse().unwrap();
        trace.complete();
        assert_eq!(trace, EXAMPLE1_COMPLETE.parse().unwrap());
        assert_eq!(290521, trace.time());
    }

    #[test]
    fn part1_example2() {
        let trace: Trace = EXAMPLE2_COMPLETE.parse().unwrap();
        assert_eq!(50104, trace.time());
    }

    #[test]
    fn part1_example3() {
        let mut trace: Trace = EXAMPLE3.parse().unwrap();
        trace.complete();
        assert_eq!(trace, EXAMPLE3_COMPLETE.parse().unwrap());
        assert_eq!(1853455, trace.time());
    }
}
