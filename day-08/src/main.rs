use std::mem;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = generate_password(INPUT);
    println!("{part1}");
    assert_eq!("tbqvkptbqjfqvftb", part1);
}

fn generate_password(instructions: &str) -> String {
    let mut lines = instructions.lines();

    let seed = lines.next().unwrap();
    let (_, seed) = seed.split_once(": ").unwrap();

    let start = lines.next().unwrap();
    let (_, start) = start.split_once(": ").unwrap();
    let start = start.parse::<usize>().unwrap();

    let length = lines.next().unwrap();
    let (_, length) = length.split_once(": ").unwrap();
    let length = length.parse::<usize>().unwrap();

    let mut current = String::from(seed);
    let mut next = String::new();
    let mut i = 0;

    while current.len() < start + length {
        next.clear();
        next.push_str(&current);

        let x = &current[i..][..i + 1];
        next.extend(x.chars().rev());

        // eprintln!("Current:  {current}");
        // eprintln!("Selected: {x}");
        // eprintln!("Next:     {next}");

        mem::swap(&mut current, &mut next);
        i += 1;
    }

    current[start - 1..][..length].to_string()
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
}
