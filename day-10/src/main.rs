use std::{
    array, cmp,
    collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque, btree_map::Entry},
    iter,
};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = product_of_minimum_instructions(INPUT);
    eprintln!("{part1}");
    assert_eq!(29684121600, part1);

    let part2 = product_of_minimum_instructions_broadcast(INPUT);
    eprintln!("{part2}");
    assert_eq!(655672320, part2);
}

fn product_of_minimum_instructions(input: &str) -> usize {
    regions(input)
        .map(|(grid, starts, ends)| {
            starts
                .iter()
                .map(|&s| find_path(&grid, &ends, s))
                .sum::<usize>()
        })
        .product()
}

fn product_of_minimum_instructions_broadcast(input: &str) -> usize {
    regions(input)
        .map(|(grid, starts, ends)| find_path_broadcast(&grid, &starts, &ends))
        .product()
}

type Coordinate = [usize; 2];

type Grid = BTreeSet<Coordinate>;
type Starts = Vec<Coordinate>;
type Ends = Vec<Coordinate>;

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

#[derive(Debug, Eq)]
struct HeapEntry {
    coords: Starts,
    distance: Vec<usize>,
    depth: usize,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.best_possible_final_depth() == other.best_possible_final_depth()
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        self.best_possible_final_depth()
            .cmp(&other.best_possible_final_depth())
            .reverse()
    }
}

impl HeapEntry {
    fn best_possible_final_depth(&self) -> usize {
        let furthest_distance = self.distance.iter().max().unwrap();
        furthest_distance + self.depth
    }
}

fn find_path_broadcast(grid: &Grid, starts: &Starts, ends: &Ends) -> usize {
    let starts = starts.clone();
    let distances = distance_map(grid, ends);
    let total_distance = |coords: &Starts| coords.iter().map(|s| distances[s]).collect::<Vec<_>>();

    let start_distance = total_distance(&starts);
    let mut to_visit = BinaryHeap::from([HeapEntry {
        coords: starts,
        distance: start_distance,
        depth: 0,
    }]);

    let mut visited = BTreeMap::new();

    while let Some(heap_entry) = to_visit.pop() {
        if &heap_entry.coords == ends {
            return heap_entry.depth;
        }

        match visited.entry(heap_entry.coords.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(heap_entry.depth);
            }
            Entry::Occupied(mut entry) => {
                if *entry.get() <= heap_entry.depth {
                    continue;
                }
                entry.insert(heap_entry.depth);
            }
        }

        let [mut u, mut r, mut d, mut l] = array::repeat(heap_entry.coords);

        u.iter_mut().for_each(|c| *c = up(grid, *c));
        r.iter_mut().for_each(|c| *c = right(grid, *c));
        d.iter_mut().for_each(|c| *c = down(grid, *c));
        l.iter_mut().for_each(|c| *c = left(grid, *c));

        for next in [u, r, d, l] {
            let depth = heap_entry.depth + 1;
            let distance = total_distance(&next);
            let next = HeapEntry {
                coords: next,
                distance,
                depth,
            };

            to_visit.push(next);
        }
    }

    panic!("Could not find path");
}

fn distance_map(grid: &Grid, ends: &Ends) -> BTreeMap<Coordinate, usize> {
    let mut visited = BTreeMap::new();
    let mut to_visit = VecDeque::from_iter(ends.iter().map(|&e| (e, 0)));

    while let Some((current, depth)) = to_visit.pop_front() {
        visited.insert(current, depth);

        for neighbor in neighbors(grid, current) {
            if !visited.contains_key(&neighbor) {
                to_visit.push_back((neighbor, depth + 1));
            }
        }
    }

    visited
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

fn up(grid: &Grid, current: Coordinate) -> Coordinate {
    dir(grid, current, |x, y| Some([x, y.checked_sub(1)?]))
}

fn right(grid: &Grid, current: Coordinate) -> Coordinate {
    dir(grid, current, |x, y| Some([x.checked_add(1)?, y]))
}

fn down(grid: &Grid, current: Coordinate) -> Coordinate {
    dir(grid, current, |x, y| Some([x, y.checked_add(1)?]))
}

fn left(grid: &Grid, current: Coordinate) -> Coordinate {
    dir(grid, current, |x, y| Some([x.checked_sub(1)?, y]))
}

fn dir(
    grid: &Grid,
    current: Coordinate,
    f: impl FnOnce(usize, usize) -> Option<Coordinate>,
) -> Coordinate {
    let [x, y] = current;

    f(x, y).filter(|c| grid.contains(c)).unwrap_or(current)
}

fn regions(input: &str) -> impl Iterator<Item = (Grid, Starts, Ends)> {
    let mut lines = input.lines();
    iter::from_fn(move || {
        let mut grid = BTreeSet::new();
        let mut starts = Vec::new();
        let mut ends = Vec::new();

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
                    starts.push(coord);
                }
                if e {
                    ends.push(coord);
                }
            }
        }

        (!grid.is_empty()).then_some((grid, starts, ends))
    })
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        assert_eq!(48384, product_of_minimum_instructions(EXAMPLE));
    }

    #[test]
    fn part2() {
        assert_eq!(
            21 * 16 * 34,
            product_of_minimum_instructions_broadcast(EXAMPLE),
        );
    }
}
