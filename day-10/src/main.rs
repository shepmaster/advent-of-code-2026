use std::{
    collections::{BTreeSet, VecDeque},
    iter,
};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = product_of_minimum_instructions(INPUT);
    eprintln!("{part1}");
    assert_eq!(29684121600, part1);
}

fn product_of_minimum_instructions(input: &str) -> usize {
    let mut lines = input.lines();
    let regions = iter::from_fn(|| {
        let mut grid = BTreeSet::new();
        let mut starts = BTreeSet::new();
        let mut ends = BTreeSet::new();

        let lines = lines.by_ref().take_while(|l| !l.trim().is_empty());
        for (y, l) in lines.enumerate() {
            for (x, c) in l.chars().enumerate() {
                let [g, s, e] = match c {
                    '#' => [false, false, false],
                    '@' => [true, true, false],
                    '.' => [true, false, false],
                    'S' => [true, false, true],
                    _ => panic!("Unknown character {c:?}"),
                };

                let coord = [x, y];

                if g {
                    grid.insert(coord);
                }
                if s {
                    starts.insert(coord);
                }
                if e {
                    ends.insert(coord);
                }
            }
        }

        (!grid.is_empty()).then_some((grid, starts, ends))
    });

    regions
        .map(|(grid, starts, ends)| {
            starts
                .iter()
                .map(|&s| find_path(&grid, &ends, s))
                .sum::<usize>()
        })
        .product()
}

type Coordinate = [usize; 2];

type Grid = BTreeSet<Coordinate>;
type Ends = BTreeSet<Coordinate>;

fn find_path(grid: &Grid, ends: &Ends, start: Coordinate) -> usize {
    let mut visited = BTreeSet::new();
    let mut to_visit = VecDeque::from([(start, 0)]);

    while let Some((current, depth)) = to_visit.pop_front() {
        if ends.contains(&current) {
            return depth;
        }
        visited.insert(current);

        for neighbor in neighbors(grid, current) {
            if !visited.contains(&neighbor) {
                to_visit.push_back((neighbor, depth + 1));
            }
        }
    }

    panic!("Could not find path");
}

fn neighbors(grid: &Grid, current: Coordinate) -> impl Iterator<Item = Coordinate> {
    let [x, y] = current;

    let u = (|| Some([x, y.checked_sub(1)?]))();
    let r = (|| Some([x.checked_add(1)?, y]))();
    let d = (|| Some([x, y.checked_add(1)?]))();
    let l = (|| Some([x.checked_sub(1)?, y]))();

    [u, r, d, l]
        .into_iter()
        .flatten()
        .filter(|c| grid.contains(c))
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        assert_eq!(48384, product_of_minimum_instructions(EXAMPLE));
    }
}
