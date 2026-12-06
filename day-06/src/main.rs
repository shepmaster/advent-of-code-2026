use std::{
    collections::{BTreeMap, BTreeSet},
    iter, mem,
};

const INPUT: &str = include_str!("../input.txt");
const INPUT_PINS: Pins = [(47, 30), (29, 59), (56, 35)];
const INPUT_TARGET_ID: &str = "2026";

fn main() {
    let part1 = middle_light(INPUT);
    println!("{part1}");
    assert_eq!("787", part1);

    let part2 = coordinates_of_target(INPUT, INPUT_PINS, INPUT_TARGET_ID);
    println!("{part2:?}");
    assert_eq!((32, 50), part2);
}

// On further review, this *might* only work by luck. I assume that
// the square is fully filled in, but I'm not sure that's
// guaranteed. It does appear to be true for my input though.
fn middle_light(instructions: &str) -> &str {
    let mut graph = parse_graph(instructions);

    while graph.len() > 1 {
        let to_remove = graph
            .iter()
            .filter_map(|(id, connections)| (connections.len() < 4).then_some(id))
            .copied()
            .collect::<BTreeSet<_>>();

        graph.retain(|id, connections| {
            connections.retain(|c| !to_remove.contains(c));
            !to_remove.contains(id)
        });
    }

    let (id, connections) = graph.iter().next().unwrap();
    assert!(connections.is_empty());
    id
}

type Graph<'a> = BTreeMap<&'a str, Vec<&'a str>>;
type Coordinate = (usize, usize);
type Pins = [Coordinate; 3];
type Delta = (isize, isize);

fn coordinates_of_target(instructions: &str, pins: Pins, id: &str) -> Coordinate {
    let graph = parse_graph(instructions);

    // Find the corners of the square
    let corners = graph
        .iter()
        .filter_map(|(id, connections)| (connections.len() == 2).then_some(id))
        .copied()
        .collect::<Vec<_>>();
    let corners: [_; 4] = *corners.as_array().unwrap();

    // Find adjacent corners by their distance away being the square root
    let edge_length = graph.len().isqrt();

    let [arbitrary_corner, others @ ..] = corners;
    let adjacent_corner_path = others
        .iter()
        .flat_map(|c| edge_connected_in_n_steps(&graph, arbitrary_corner, c, edge_length - 1))
        .next()
        .expect("Must have at least one adjacent corner");

    // Alternative: could have found one corner (connections.len == 2)
    // and then done a search to find the closest corner. No need to
    // find all four corners.

    // Assume the two corners are the bottom edge of the square. Fill
    // in those coordinates, then propagate coordinates upwards from
    // there in a wave.
    let mut mapping = BTreeMap::new();
    let mut wave = BTreeSet::new();
    let mut next_wave = BTreeSet::new();

    let y = 0_usize;
    for (x, &id) in adjacent_corner_path.iter().enumerate() {
        mapping.insert(id, (x, y));
        wave.insert(id);
    }

    while mapping.len() != graph.len() {
        for &w in &wave {
            let connections = graph.get(w).unwrap();
            let prev_coord = mapping.get(w).unwrap();

            // There should only be one connection that we haven't
            // seen before: the one to the north.
            let &north = connections
                .iter()
                .find(|&&c| !mapping.contains_key(&c))
                .unwrap();

            mapping.insert(north, (prev_coord.0, prev_coord.1 + 1));
            next_wave.insert(north);
        }

        mem::swap(&mut wave, &mut next_wave);
        next_wave.clear();
    }

    // Now we need to rotate, flip, and translate the assigned
    // coordinates to match the initial pinned locations.

    let &raw_1 = mapping.get("1").unwrap();
    let &raw_2 = mapping.get("2").unwrap();
    let &raw_3 = mapping.get("3").unwrap();
    let raws = [raw_1, raw_2, raw_3];

    let transformer = Transformer { edge_length };

    let (do_flip, n_rotations, translate) = find_transformation(pins, raws, transformer);

    // And apply the same transform to the target coordinates
    let &raw_target_coordinates = mapping.get(id).unwrap();
    let mut final_target_coordinates = raw_target_coordinates;

    if do_flip {
        final_target_coordinates = transformer.flip_one(final_target_coordinates);
    }
    for _ in 0..n_rotations {
        final_target_coordinates = transformer.rotate_one(final_target_coordinates);
    }
    final_target_coordinates = transformer.translate_one(final_target_coordinates, translate);

    final_target_coordinates
}

#[derive(Debug, Copy, Clone)]
struct Transformer {
    edge_length: usize,
}

impl Transformer {
    fn delta(self, coords: Pins) -> [Delta; 3] {
        [
            self.delta_one(coords[0], coords[1]),
            self.delta_one(coords[1], coords[2]),
            self.delta_one(coords[2], coords[0]),
        ]
    }

    fn delta_one(self, a: Coordinate, b: Coordinate) -> Delta {
        (
            usize::checked_signed_diff(a.0, b.0).unwrap(),
            usize::checked_signed_diff(a.1, b.1).unwrap(),
        )
    }

    fn rotations(self, coords: Pins) -> impl Iterator<Item = Pins> {
        iter::successors(Some(coords), move |&coords| Some(self.rotate(coords))).take(4)
    }

    fn rotate(self, coords: Pins) -> Pins {
        coords.map(|c| self.rotate_one(c))
    }

    fn rotate_one(self, coord: Coordinate) -> Coordinate {
        (coord.1, self.edge_length - coord.0)
    }

    fn flip(self, coords: Pins) -> Pins {
        coords.map(|c| self.flip_one(c))
    }

    fn flip_one(self, coord: Coordinate) -> Coordinate {
        (coord.1, coord.0)
    }

    fn translate_one(self, coord: Coordinate, delta: Delta) -> Coordinate {
        (
            usize::strict_sub_signed(coord.0, delta.0),
            usize::strict_sub_signed(coord.1, delta.1),
        )
    }
}

fn find_transformation(pins: Pins, raws: Pins, transformer: Transformer) -> (bool, usize, Delta) {
    let pin_deltas = transformer.delta(pins);

    for do_flip in [false, true] {
        let base = if do_flip {
            transformer.flip(raws)
        } else {
            raws
        };

        for (n_rotations, rotated) in transformer.rotations(base).enumerate() {
            let these_deltas = transformer.delta(rotated);
            if these_deltas == pin_deltas {
                let delta = transformer.delta_one(rotated[0], pins[0]);
                return (do_flip, n_rotations, delta);
            }
        }
    }

    panic!("No transformation found");
}

fn edge_connected_in_n_steps<'a>(
    graph: &Graph<'a>,
    a: &'a str,
    b: &'a str,
    n_steps: usize,
) -> Option<Vec<&'a str>> {
    let mut visited = BTreeSet::from_iter([a]);
    let mut to_visit = BTreeSet::from_iter([vec![a]]);
    let mut next_to_visit = BTreeSet::new();

    for _ in 0..n_steps {
        for path in &to_visit {
            let &start = path.last().unwrap();
            let connections = graph.get(&start).unwrap();

            // eprintln!("{start} -> {connections:?}");

            if connections.len() == 4 {
                // Definitely not an edge
                continue;
            }

            for &connection in connections {
                if !visited.contains(connection) {
                    let mut path = path.clone();
                    path.push(connection);
                    next_to_visit.insert(path);
                    visited.insert(connection);
                }
            }
        }

        mem::swap(&mut to_visit, &mut next_to_visit);
        next_to_visit.clear();
    }

    // eprintln!("{to_visit:?}");
    to_visit.into_iter().find(|path| path.last() == Some(&b))
}

fn parse_graph(instructions: &str) -> Graph<'_> {
    let mut graph = BTreeMap::new();
    for line in instructions.lines() {
        let (id, connections) = line.split_once("-").unwrap();
        for connection in connections.split(",") {
            graph.entry(id).or_insert_with(Vec::new).push(connection);
            graph.entry(connection).or_insert_with(Vec::new).push(id);
        }
    }
    graph
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");
    const EXAMPLE_PINS: Pins = [(11, 20), (10, 22), (12, 20)];
    const EXAMPLE_TARGET_ID: &str = "7";

    #[test]
    fn part1() {
        assert_eq!("6", middle_light(EXAMPLE));
    }

    #[test]
    fn part2() {
        assert_eq!(
            (12, 22),
            coordinates_of_target(EXAMPLE, EXAMPLE_PINS, EXAMPLE_TARGET_ID)
        );
    }
}
