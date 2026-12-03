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

    let part2 = n_squares_rotated(INPUT);
    eprintln!("{part2}");
    assert_eq!(1242, part2);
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

fn n_squares_rotated(grid: &str) -> usize {
    let mut points = BTreeSet::new();

    let grid = grid.trim();
    for (y, line) in grid.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
            }
        }
    }

    points
        .iter()
        .copied()
        .flat_map(|start| {
            points
                .iter()
                .copied()
                // Look for candidates that are right and down from
                // the start. Ignoring those in the same column as
                // they will be covered by the ones on the same row.
                .filter(move |&candidate| candidate.0 > start.0 && candidate.1 >= start.1)
                .map(move |candidate| (start, candidate))
        })
        .filter(|&(start, candidate)| {
            // eprintln!("{start:?} vs {candidate:?}");

            let dx = candidate.0 - start.0;
            let dy = candidate.1 - start.1;

            let apply_rotated_delta = |pt: (usize, usize)| {
                let x = pt.0.checked_sub(dy)?;
                let y = pt.1.checked_add(dx)?;
                Some((x, y))
            };

            let Some(bottom_left) = apply_rotated_delta(start) else {
                return false;
            };
            let Some(bottom_right) = apply_rotated_delta(candidate) else {
                return false;
            };

            points.contains(&bottom_left) && points.contains(&bottom_right)
        })
        .count()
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

    const EXAMPLE_ROTATED_1_A: &str = r"
#...#
.....
.....
.....
#...#
";

    const EXAMPLE_ROTATED_1_B: &str = r"
.#...
....#
.....
#....
...#.
";

    const EXAMPLE_ROTATED_1_C: &str = r"
..#..
.....
#...#
.....
..#..
";

    const EXAMPLE_ROTATED_1_D: &str = r"
....#..
.......
#......
.......
......#
.......
..#....
";

    const EXAMPLE_ROTATED_6_A: &str = r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    const EXAMPLE_ROTATED_6_B: &str = r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const EXAMPLE_ROTATED_5_A: &str = r"
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_ROTATED_196_A: &str = r"
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn part_2_one_square() {
        assert_eq!(1, n_squares_rotated(EXAMPLE_ROTATED_1_A));
        assert_eq!(1, n_squares_rotated(EXAMPLE_ROTATED_1_B));
        assert_eq!(1, n_squares_rotated(EXAMPLE_ROTATED_1_C));
        assert_eq!(1, n_squares_rotated(EXAMPLE_ROTATED_1_D));
    }

    #[test]
    fn part_2_six_squares() {
        assert_eq!(6, n_squares_rotated(EXAMPLE_ROTATED_6_A));
        assert_eq!(6, n_squares_rotated(EXAMPLE_ROTATED_6_B));
    }

    #[test]
    fn part_2_five_squares() {
        assert_eq!(5, n_squares_rotated(EXAMPLE_ROTATED_5_A));
    }

    #[test]
    fn part_2_one_hundred_ninety_six_squares() {
        assert_eq!(196, n_squares_rotated(EXAMPLE_ROTATED_196_A));
    }
}
