use std::collections::{BTreeMap, BTreeSet};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = middle_light(INPUT);
    println!("{part1}");
    assert_eq!("787", part1);
}

fn middle_light(instructions: &str) -> &str {
    let mut graph = BTreeMap::new();
    for line in instructions.lines() {
        let (id, connections) = line.split_once("-").unwrap();
        for connection in connections.split(",") {
            graph.entry(id).or_insert_with(Vec::new).push(connection);
            graph.entry(connection).or_insert_with(Vec::new).push(id);
        }
    }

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

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        assert_eq!("6", middle_light(EXAMPLE));
    }
}
