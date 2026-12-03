use itertools::Itertools;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Bound,
};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = n_squares(INPUT);
    eprintln!("{part1}");
    assert_eq!(327, part1);
}

fn n_squares(grid: &str) -> usize {
    let mut points = BTreeSet::new();
    let mut index_by_x = BTreeMap::<_, BTreeSet<_>>::new();
    let mut index_by_y = BTreeMap::<_, BTreeSet<_>>::new();

    let grid = grid.trim();
    for (y, line) in grid.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
                index_by_x.entry(x).or_default().insert(y);
                index_by_y.entry(y).or_default().insert(x);
            }
        }
    }

    points
        .iter()
        .map(|&(x, y)| {
            use Bound::*;

            let Some(y_candidates) = index_by_x.get(&x) else {
                return 0;
            };
            let Some(x_candidates) = index_by_y.get(&y) else {
                return 0;
            };

            let x_candidates = x_candidates.range((Excluded(x), Unbounded));
            let y_candidates = y_candidates.range((Excluded(y), Unbounded));

            x_candidates
                .cartesian_product(y_candidates)
                // Ensure it's a square
                .filter(|&(&ex, &ey)| ex - x == ey - y)
                // And that the last point exists
                .filter(|&(&x, &y)| points.contains(&(x, y)))
                .count()
        })
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE_1_A: &str = r"
#...#
.....
.....
.....
#...#
";

    const EXAMPLE_1_B: &str = r"
.#..#
.....
.....
.#..#
.....
";

    const EXAMPLE_1_C: &str = r"
.....
.....
.##..
.##..
.....
";

    const EXAMPLE_1_D: &str = r"
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_2_A: &str = r"
#..#
.##.
.##.
#..#
";

    const EXAMPLE_2_B: &str = r"
#...#
.....
..#.#
.....
#.#.#
";

    const EXAMPLE_2_C: &str = r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const EXAMPLE_2_D: &str = r"
.##..
.##.#
.....
#.##.
..##.
";

    const EXAMPLE_5_A: &str = r"
#.#.#
.....
#.#.#
.....
#.#.#
";

    const EXAMPLE_30_A: &str = r"
#####
#####
#####
#####
#####
";

    #[test]
    fn part_1_one_square() {
        assert_eq!(1, n_squares(EXAMPLE_1_A));
        assert_eq!(1, n_squares(EXAMPLE_1_B));
        assert_eq!(1, n_squares(EXAMPLE_1_C));
        assert_eq!(1, n_squares(EXAMPLE_1_D));
    }

    #[test]
    fn part_1_two_squares() {
        assert_eq!(2, n_squares(EXAMPLE_2_A));
        assert_eq!(2, n_squares(EXAMPLE_2_B));
        assert_eq!(2, n_squares(EXAMPLE_2_C));
        assert_eq!(2, n_squares(EXAMPLE_2_D));
    }

    #[test]
    fn part_1_five_squares() {
        assert_eq!(5, n_squares(EXAMPLE_5_A));
    }

    #[test]
    fn part_1_thirty_squares() {
        assert_eq!(30, n_squares(EXAMPLE_30_A));
    }
}
