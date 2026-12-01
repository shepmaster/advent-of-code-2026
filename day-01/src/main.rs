use std::collections::BTreeMap;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let r = product_of_top_three(INPUT);
    eprintln!("{r}");
    assert_eq!(329571312, r);
}

fn product_of_top_three(example: &str) -> u64 {
    let mut counts = BTreeMap::new();
    for n in example.lines().map(|n| n.parse::<u64>().unwrap()) {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_unstable_by_key(|(_k, v)| *v);

    counts.iter().rev().take(3).map(|(k, _v)| k).product()
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(186276, product_of_top_three(EXAMPLE));
    }
}
