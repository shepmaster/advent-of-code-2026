use std::collections::BTreeMap;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let s = Solution::new(INPUT).unwrap();

    let r = s.top_product();
    eprintln!("{r}");
    assert_eq!(329571312, r);

    let r = s.bottom_product();
    eprintln!("{r}");
    assert_eq!(158870400, r);
}

struct Solution(Vec<(u64, u64)>);

impl Solution {
    const N: usize = 3;

    fn new(s: &str) -> Result<Self, std::num::ParseIntError> {
        let mut counts = BTreeMap::new();
        for n in s.lines().map(str::parse) {
            let n = n?;
            *counts.entry(n).or_insert(0) += 1;
        }

        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_unstable_by_key(|(_k, v)| *v);

        Ok(Self(counts))
    }

    fn top_product(&self) -> u64 {
        self.ids().rev().take(Self::N).product()
    }

    fn bottom_product(&self) -> u64 {
        self.ids().take(Self::N).product()
    }

    fn ids(&self) -> impl DoubleEndedIterator<Item = u64> {
        self.0.iter().map(|&(k, _v)| k)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1_example() {
        let s = Solution::new(EXAMPLE).unwrap();
        assert_eq!(186276, s.top_product());
    }

    #[test]
    fn part2_example() {
        let s = Solution::new(EXAMPLE).unwrap();
        assert_eq!(193050, s.bottom_product());
    }
}
