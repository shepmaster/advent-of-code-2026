use std::ops;

const INPUT: &str = include_str!("../input.txt");
const OFFSET: usize = 100_000_000_000_000;

fn main() {
    let part1 = generate_password(INPUT);
    println!("{part1}");
    assert_eq!("tbqvkptbqjfqvftb", part1);

    let part2 = generate_password_secure(INPUT);
    println!("{part2}");
    assert_eq!("fkpttfvqjfkpqbqj", part2);
}

fn generate_password(instructions: &str) -> String {
    generate_password_with_offset(instructions, 0)
}

fn generate_password_secure(instructions: &str) -> String {
    generate_password_with_offset(instructions, OFFSET)
}

fn generate_password_with_offset(instructions: &str, offset: usize) -> String {
    let mut lines = instructions.lines();

    let seed = lines.next().unwrap();
    let (_, seed) = seed.split_once(": ").unwrap();

    let start = lines.next().unwrap();
    let (_, start) = start.split_once(": ").unwrap();
    let start = start.parse::<usize>().unwrap();

    let length = lines.next().unwrap();
    let (_, length) = length.split_once(": ").unwrap();
    let length = length.parse::<usize>().unwrap();

    let start = start - 1 + offset;

    (start..)
        .take(length)
        .map(|x| {
            let idx = find_index_recursive(seed.len(), x);
            &seed[idx..][..1]
        })
        .collect()
}

fn find_index_recursive(base_length: usize, mut x: usize) -> usize {
    while x >= base_length {
        x = find_index_unchecked(base_length, x);
    }
    x
}

#[cfg(test)]
fn find_index(base_length: usize, x: usize) -> usize {
    if x < base_length {
        x
    } else {
        find_index_unchecked(base_length, x)
    }
}

fn find_index_unchecked(base_length: usize, x: usize) -> usize {
    let (n, range) = find_n(base_length, x);

    let n_to_end = range.end - x - 1;
    n - 1 + n_to_end
}

fn find_n(base_length: usize, x: usize) -> (usize, ops::Range<usize>) {
    let mut n = 0;
    let mut start = 0;
    let mut end = base_length;

    while !(start..end).contains(&x) {
        n += 1;

        start = end;
        end = start + n;
    }

    (n, start..end)
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        let password = generate_password(EXAMPLE);
        assert_eq!("dceacbed", password);
    }

    #[test]
    fn part2() {
        let password = generate_password_secure(EXAMPLE);
        assert_eq!("edebcaac", password);
    }

    #[test]
    fn finding_n() {
        let data = [
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (4, 0),
            (5, 1),
            (6, 2),
            (7, 2),
            (8, 3),
            (9, 3),
            (10, 3),
            (11, 4),
            (12, 4),
            (13, 4),
            (14, 4),
        ];

        for (x, n) in data {
            assert_eq!(n, find_n(5, x).0);
        }
    }

    #[test]
    fn finding_n_big() {
        // mostly ensuring this isn't super slow
        assert_eq!(14142136, find_n(5, OFFSET).0);
        assert_eq!(14142136, find_n(8, OFFSET).0);
    }

    #[test]
    fn finding_index() {
        let data = [
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 0),
            (6, 2),
            (7, 1),
            (8, 4),
            (9, 3),
            (10, 2),
            (11, 6),
            (12, 5),
            (13, 4),
            (14, 3),
        ];

        for (x, idx) in data {
            assert_eq!(idx, find_index(5, x), "X: {x}");
        }
    }

    #[test]
    fn finding_index_recursive() {
        let data = [
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 0),
            (6, 2),
            (7, 1),
            (8, 4),
            (9, 3),
            (10, 2),
            (11, 2),
            (12, 0),
            (13, 4),
            (14, 3),
        ];

        for (x, idx) in data {
            assert_eq!(idx, find_index_recursive(5, x), "X: {x}");
        }
    }
}
