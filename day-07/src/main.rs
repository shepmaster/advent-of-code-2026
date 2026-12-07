use std::collections::BTreeMap;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = find_the_shovel(INPUT);
    eprintln!("{part1:?}");
    assert_eq!([12663, 19080], part1);
}

type Coordinate = [i32; 2];

enum Instruction<L> {
    Absolute(Coordinate),
    Relative { base: L, by: Coordinate },
    Between { a: L, b: L },
}

type Instructions<'a> = BTreeMap<&'a str, Instruction<&'a str>>;

fn find_the_shovel(instructions: &str) -> Coordinate {
    let instructions = parse_instructions(instructions);

    coordinates_for(&instructions, "SHOVEL")
}

fn coordinates_for(instructions: &Instructions, target: &str) -> [i32; 2] {
    fn recur<'a>(
        cache: &mut BTreeMap<&'a str, Coordinate>,
        instructions: &Instructions<'a>,
        target: &'a str,
    ) -> Coordinate {
        if let Some(coord) = cache.get(target).copied() {
            // eprintln!("{target} => {coord:?} (CACHED)");
            return coord;
        }

        let coord = match *instructions.get(target).unwrap() {
            Instruction::Absolute(coord) => coord,

            Instruction::Relative { base, by } => {
                let coord_base = recur(cache, instructions, base);
                [coord_base[0] + by[0], coord_base[1] + by[1]]
            }

            Instruction::Between { a, b } => {
                let [coord_a, coord_b] = [a, b].map(|c| recur(cache, instructions, c));
                let x_sum = coord_a[0] + coord_b[0];
                let y_sum = coord_a[1] + coord_b[1];
                assert_eq!(x_sum % 2, 0);
                assert_eq!(y_sum % 2, 0);
                [x_sum / 2, y_sum / 2]
            }
        };

        cache.insert(target, coord);
        // eprintln!("{target} => {coord:?}");
        coord
    }

    let mut cache = BTreeMap::new();

    recur(&mut cache, instructions, target)
}

fn parse_instructions(instructions: &str) -> Instructions<'_> {
    let parse_coord = |line: &str| {
        let (x, y) = line.split_once(",").unwrap();
        [x, y].map(|c| c.trim().parse().unwrap())
    };

    let mut parsed = BTreeMap::new();

    for line in instructions.lines() {
        let (label, line) = line.split_once(" ").unwrap();
        let line = line.strip_prefix("is ").unwrap();
        let instruction = if let Some(line) = line.strip_prefix("at") {
            let coord = parse_coord(line);
            Instruction::Absolute(coord)
        } else if let Some(line) = line.strip_prefix("between") {
            let (a, b) = line.split_once(" and ").unwrap();
            let [a, b] = [a, b].map(|s| s.trim());
            Instruction::Between { a, b }
        } else {
            let (coord, base) = line.split_once(" from ").unwrap();
            let by = parse_coord(coord);
            Instruction::Relative { base, by }
        };

        parsed.insert(label, instruction);
    }

    parsed
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        assert_eq!([10185, 13797], find_the_shovel(EXAMPLE));
    }
}
