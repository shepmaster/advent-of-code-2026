#![feature(cmp_minmax)]

use itertools::Itertools;
use std::{
    array, cmp,
    collections::{BTreeMap, BTreeSet},
    mem, ops,
};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let mut solver = Solver::new(INPUT);

    let part1 = solver.solve("SHOVEL");
    eprintln!("{part1:?}");
    assert_eq!(Position([12663, 19080]), part1);

    let part2 = solver.solve("X");
    eprintln!("{part2:?}");
    // Was dividing by two when it wasn't divisible.
    assert_ne!(Position([16947, 19409]), part2);
    assert_eq!(Position([17132, 18989]), part2);
}

struct Solver<'a> {
    rules: Rules<'a>,
    aliases: Aliases<'a>,
    resolved: BTreeMap<&'a str, Position>,
}

impl<'a> Solver<'a> {
    fn new(input: &'a str) -> Self {
        let mut rules = parse_rules(input);
        let aliases = iterate_to_fixpoint(&mut rules);

        Self {
            rules,
            aliases,
            resolved: Default::default(),
        }
    }

    fn solve(&mut self, target: &'a str) -> Position {
        let target = self.aliases.get(target);

        if let Some(&pos) = self.resolved.get(target) {
            return pos;
        }

        self.solve_by_waves(target)
    }

    fn solve_by_waves(&mut self, target: &'a str) -> Position {
        loop {
            let n_start = self.resolved.len();

            self.solve_by_waves_one_step();

            if let Some(&pos) = self.resolved.get(target) {
                return pos;
            }

            let n_end = self.resolved.len();

            // dbg!(n_start, n_end);
            if n_start == n_end {
                self.dump();
                panic!("Nope");
            }
        }
    }

    fn solve_by_waves_one_step(&mut self) {
        for (&label, ruleset) in &self.rules.0 {
            if self.resolved.contains_key(label) {
                continue;
            };

            let get = |l: &str| self.resolved.get(&l).copied();

            let position = ruleset.0.iter().find_map(|rule| {
                // eprintln!("{label:<6} := {rule:?}");

                let p = match *rule {
                    Rule::Absolute(p) => p,

                    Rule::Relative(l, d) => {
                        let l = get(l)?;
                        l + d
                    }

                    Rule::Midpoint(a, b) => {
                        let a = get(a)?;
                        let b = get(b)?;
                        Position::midpoint(a, b)?
                    }

                    Rule::Extend(a, b) => {
                        let a = get(a)?;
                        let b = get(b)?;
                        Position::extend(a, b)
                    }
                };

                Some((p, rule))
            });

            if let Some((position, _rule)) = position {
                let old_position = self.resolved.insert(label, position);
                if let Some(old_position) = old_position {
                    assert_eq!(old_position, position)
                }
            }
        }
    }

    fn dump(&self) {
        for (&label, ruleset) in &self.rules.0 {
            let pp = |p: Position| {
                let [x, y] = p.0;
                format!("[{x}, {y}]")
            };

            let pr = |l: &str| match self.resolved.get(l) {
                Some(&p) => pp(p),
                None => l.to_string(),
            };

            eprintln!("# {label}");
            if let Some(&p) = self.resolved.get(label) {
                let p = pp(p);
                eprintln!("  {p}");
            } else {
                for rule in &ruleset.0 {
                    match rule {
                        Rule::Absolute(_) => panic!(),

                        Rule::Relative(l, delta) => eprintln!("  {l} + {delta:?}"),

                        Rule::Midpoint(a, b) => {
                            let a = pr(a);
                            let b = pr(b);

                            eprintln!("  mid({a}, {b})");
                        }

                        Rule::Extend(a, b) => {
                            let a = pr(a);
                            let b = pr(b);

                            eprintln!("  ext({a}, {b})");
                        }
                    }
                }
            }
        }

        eprintln!(
            "Found positions for {} labels, but there are {} labels with a total of {} rules",
            self.resolved.len(),
            self.rules.n_labels(),
            self.rules.n_rules(),
        );
    }
}

fn iterate_to_fixpoint<'a>(rules: &mut Rules<'a>) -> Aliases<'a> {
    let mut aliases = Aliases::default();

    loop {
        let n_rules_start = rules.n_rules();
        let n_aliases_start = aliases.len();

        fixpoint_step_expand(rules);
        fixpoint_step_contract(rules, &mut aliases);

        let n_rules_end = rules.n_rules();
        let n_aliases_end = aliases.len();

        // dbg!(n_rules_start, n_rules_end, n_aliases_start, n_aliases_end);
        if n_rules_start == n_rules_end && n_aliases_start == n_aliases_end {
            break;
        }
    }

    // explore_relative_chain(rules);

    aliases
}

// Can we walk a chain of `Rule::Relative` and sum up to a total delta
// of zero, but at a different node than we started at? If so, those
// are aliases.
// fn explore_relative_chain(rules: &Rules<'_>) {
//     fn recur<'a>(
//         rules: &Rules<'a>,
//         path: &mut Vec<&'a str>,
//         start: &'a str,
//         current: &'a str,
//         total_delta: Delta,
//         aliases: &mut Aliases<'a>,
//     ) {
//         let ruleset = rules.0.get(current).unwrap();

//         path.push(current);
//         let mut path = mem::DropGuard::new(path, |p| {
//             p.pop();
//         });
//         //eprintln!("{path:?} :: {total_delta:?}");

//         for (next_label, delta) in ruleset.relatives() {
//             let this_delta = total_delta + delta;

//             if next_label == start {
//                 assert!(this_delta.is_zero());
//             }

//             if path.contains(&next_label) {
//                 continue;
//             }

//             if this_delta.is_zero() {
//                 aliases.add(start, current);
//             }

//             recur(rules, &mut *path, start, next_label, this_delta, aliases);
//         }
//     }

//     let mut path = Vec::new();
//     let mut aliases = Aliases::default();

//     for &label in rules.0.keys() {
//         recur(rules, &mut path, label, label, Delta::ZERO, &mut aliases);
//     }

//     eprintln!("########################################");
//     aliases.dump();
//     eprintln!("########################################");
// }

fn fixpoint_step_expand<'a>(rules: &mut Rules<'a>) {
    add_relative_rules(rules);
    add_midpoint_rules(rules);
    add_extend_rules(rules);
}

fn add_relative_rules(rules: &mut Rules) {
    let mut to_add = Rules::default();
    for (&label, ruleset) in &rules.0 {
        for (other, delta) in ruleset.relatives() {
            // Invert relative rules
            // L = O + d
            // implies
            // O = L - d
            to_add.add(other, Rule::Relative(label, -delta));

            if let Some(chained_ruleset) = rules.0.get(other) {
                for (chained_other, chained_delta) in chained_ruleset.relatives() {
                    if label == chained_other {
                        continue;
                    }

                    // Compress chained relative rules into a singular one
                    // O = CO + chained_delta
                    // L = CO + (d + chained_delta)
                    to_add.add(label, Rule::Relative(chained_other, delta + chained_delta));
                }
            }
        }

        for [(a, d0), (b, d1)] in ruleset.relatives().array_combinations() {
            // Establish a new relative rule between a pair of relative rules
            // L = A + d0
            // L = B + d1
            // A + d0 = B + d1

            // implies
            // A = B + (d1 - d0)
            to_add.add(a, Rule::Relative(b, d1 - d0));

            // implies
            // B = A + (d0 - d1)
            to_add.add(b, Rule::Relative(a, d0 - d1));
        }
    }
    rules.extend(to_add);
}

fn add_midpoint_rules(rules: &mut Rules<'_>) {
    let mut to_add = Rules::default();
    for (&label, ruleset) in &rules.0 {
        for [a, b] in ruleset.midpoints() {
            // L = mid(A, B)

            // let d = L - A
            // B = L + d
            // B = L + (L - A)
            to_add.add(b, Rule::Extend(a, label));

            // let d = L - B
            // A = L + d
            // A = L + (L - B)
            to_add.add(a, Rule::Extend(b, label));

            add_midpoint_diamond_rules(rules, label, a, b, &mut to_add);
        }
    }
    rules.extend(to_add);
}

// Given these rules:
//
// A is between B and M
// C is d2 from B
// N is d3 from M
// X is between C and N
//
// You can connect the nodes as so:
//
//   d1   d1
// B -> A -> M
// |         |
// | d2      | d3
// v         v
// C <- X <- N
//   d4   d4
//
// The delta from B to A is the same as A to M. Call that d1.
// The delta from N to X is the same as X to C. Call that d4.
//
// Starting at A and going clockwise, you can solve for X as:
//
// X = A + d1 + d3 + d4
//
// Starting at A and going counterclockwise, you can solve for X as:
//
// X = A - d1 + d2 - d4
//
// Adding these two equations cancels out the unknown deltas d1 / d4:
//
// 2X = 2A + d3 + d2
//
// Then reorganizing for X:
//
// X = A + (d3 + d2) / 2
//
// This can be extended for any number of consecutive relative rules
// along either arm. However, we compress consecutive relative rules
// so we don't need to worry about it.
fn add_midpoint_diamond_rules<'a>(
    rules: &Rules<'a>,
    label: &'a str,
    a: &'a str,
    b: &'a str,
    to_add: &mut Rules<'a>,
) {
    fn find_diamond_arm<'a>(rules: &Rules<'a>, label: &'a str) -> BTreeMap<[&'a str; 3], Delta> {
        let mut candidates = BTreeMap::new();

        if let Some(ruleset) = rules.0.get(label) {
            for (next_label, delta) in ruleset.relatives() {
                if let Some(ruleset) = rules.0.get(next_label) {
                    for [a, b] in ruleset.extends() {
                        let key = [a, b, next_label];
                        let old_delta = candidates.insert(key, delta);
                        if let Some(old_delta) = old_delta {
                            assert_eq!(old_delta, delta);
                        }
                    }
                }
            }
        }

        candidates
    }

    let candidates_a = find_diamond_arm(rules, a);
    let candidates_b = find_diamond_arm(rules, b);

    for (&key, &d1) in &candidates_a {
        let [_, other, _] = key;

        if label == other {
            continue;
        }

        let key_rev = {
            let mut key = key;
            key.reverse();
            key
        };

        if let Some(&d2) = candidates_b.get(&key_rev) {
            // eprintln!("Diamond:");
            // eprintln!("{label:<6} => {other:<6} + {:?}", Delta::average(d1, d2));
            to_add.add(label, Rule::Relative(other, Delta::average(d1, d2)));
        }
    }
}

fn add_extend_rules(rules: &mut Rules<'_>) {
    let mut to_add = Rules::default();
    for (&label, ruleset) in &rules.0 {
        for [a, b] in ruleset.extends() {
            to_add.add(b, Rule::Midpoint(a, label));
        }
    }
    rules.extend(to_add);
}

fn fixpoint_step_contract<'a>(rules: &mut Rules<'a>, aliases: &mut Aliases<'a>) {
    normalize_midpoints(rules);

    find_relative_aliases(rules, aliases);
    find_midpoint_aliases(rules, aliases);
    find_extend_aliases(rules, aliases);
    find_duplicate_aliases(rules, aliases);

    replace_aliases(rules, aliases);
    remove_zero_deltas(rules);
}

fn normalize_midpoints(rules: &mut Rules) {
    for ruleset in rules.0.values_mut() {
        let old_ruleset = mem::take(&mut ruleset.0);
        let new_ruleset = old_ruleset.into_iter().map(|r| r.normalize());
        ruleset.0.extend(new_ruleset);
    }
}

fn find_relative_aliases<'a>(rules: &Rules<'a>, aliases: &mut Aliases<'a>) {
    for (&label, ruleset) in &rules.0 {
        for (a, d) in ruleset.relatives() {
            if d.is_zero() {
                // eprintln!("find_relative_aliases (A)");
                aliases.add(label, a);
            }
        }

        for [(a, d1), (b, d2)] in ruleset.relatives().array_combinations() {
            if d1 == d2 {
                // eprintln!("find_relative_aliases (B)");
                aliases.add(a, b);
            }
        }
    }
}

fn find_midpoint_aliases<'a>(rules: &Rules<'a>, aliases: &mut Aliases<'a>) {
    for (&label, ruleset) in &rules.0 {
        for [a, b] in ruleset.midpoints() {
            if label == a || label == b {
                // eprintln!("find_midpoint_aliases (A)");
                aliases.add(a, b);
            }
        }

        for [[a, b], [x, y]] in ruleset.midpoints().array_combinations() {
            if a == x {
                // eprintln!("find_midpoint_aliases (B.A)");
                aliases.add(b, y);
            }
            if b == y {
                // eprintln!("find_midpoint_aliases (B.B)");
                aliases.add(a, x);
            }
        }
    }
}

fn find_extend_aliases<'a>(rules: &Rules<'a>, aliases: &mut Aliases<'a>) {
    for (&label, ruleset) in &rules.0 {
        for [a, b] in ruleset.extends() {
            if label == a || label == b {
                // eprintln!("find_extend_aliases (A)");
                aliases.add(a, b);
            }
        }

        for [[a, b], [x, y]] in ruleset.midpoints().array_combinations() {
            if a == x {
                // eprintln!("find_extend_aliases (B.A)");
                aliases.add(b, y);
            }
            if b == y {
                // eprintln!("find_extend_aliases (B.B)");
                aliases.add(a, x);
            }
        }
    }
}

fn find_duplicate_aliases<'a>(rules: &Rules<'a>, aliases: &mut Aliases<'a>) {
    let mut inverse = BTreeMap::new();
    for (&label, ruleset) in &rules.0 {
        for rule in &ruleset.0 {
            inverse
                .entry(rule)
                .or_insert_with(BTreeSet::new)
                .insert(label);
        }
    }
    for value in inverse.values() {
        for [&a, &b] in value.iter().array_combinations() {
            // eprintln!("find_duplicate_aliases");
            aliases.add(a, b);
        }
    }
}

fn replace_aliases<'a>(rules: &mut Rules<'a>, aliases: &Aliases<'a>) {
    let get = |l| aliases.get(l);

    let old_rules = mem::take(&mut rules.0);
    for (label, ruleset) in old_rules {
        let label = get(label);

        for r in ruleset.0 {
            let r = match r {
                Rule::Absolute(p) => Rule::Absolute(p),
                Rule::Relative(l, d) => Rule::Relative(get(l), d),
                Rule::Midpoint(a, b) => Rule::Midpoint(get(a), get(b)),
                Rule::Extend(a, b) => Rule::Extend(get(a), get(b)),
            };

            rules.add(label, r);
        }
    }
}

fn remove_zero_deltas(rules: &mut Rules) {
    for ruleset in rules.0.values_mut() {
        ruleset.0.retain(|r| !r.is_zero_delta());
    }
}

fn parse_rules(input: &str) -> Rules<'_> {
    let mut rules = Rules::default();

    for l in input.lines() {
        let (label, l) = l.split_once(" ").unwrap();
        let rule = if let Some(l) = l.strip_prefix("is between ") {
            let (a, b) = l.split_once(" and ").unwrap();
            Rule::Midpoint(a, b)
        } else if let Some(l) = l.strip_prefix("is at ") {
            let (x, y) = l.split_once(",").unwrap();
            let [x, y] = [x, y].map(|c| c.parse::<i32>().unwrap());
            Rule::Absolute(Position([x, y]))
        } else if let Some(l) = l.strip_prefix("is ") {
            let (d, node) = l.split_once(" from ").unwrap();
            let (dx, dy) = d.split_once(",").unwrap();
            let [dx, dy] = [dx, dy].map(|d| d.parse::<i32>().unwrap());
            Rule::Relative(node, Delta([dx, dy]))
        } else {
            panic!();
        };

        rules.add(label, rule);
    }

    rules
}

#[derive(Debug, Default)]
struct Rules<'a>(BTreeMap<&'a str, RuleSet<'a>>);

impl<'a> Rules<'a> {
    fn n_labels(&self) -> usize {
        self.0.len()
    }

    fn n_rules(&self) -> usize {
        self.0.values().map(|r| r.0.len()).sum()
    }

    fn add(&mut self, label: &'a str, rule: Rule<'a>) {
        self.0.entry(label).or_default().0.insert(rule);
    }

    fn extend(&mut self, to_add: Self) {
        for (new_label, new_ruleset) in to_add.0 {
            self.0.entry(new_label).or_default().0.extend(new_ruleset.0);
        }
    }

    #[allow(dead_code)]
    fn dump(&self) {
        for (&label, ruleset) in &self.0 {
            eprintln!("# {label}");
            for rule in &ruleset.0 {
                eprintln!("  {rule:?}");
            }
        }
    }
}

#[derive(Debug, Default)]
struct RuleSet<'a>(BTreeSet<Rule<'a>>);

impl<'a> RuleSet<'a> {
    fn relatives(&self) -> impl Iterator<Item = (&'a str, Delta)> {
        self.0.iter().filter_map(|r| match *r {
            Rule::Relative(l, d) => Some((l, d)),
            _ => None,
        })
    }

    fn midpoints(&self) -> impl Iterator<Item = [&'a str; 2]> {
        self.0.iter().filter_map(|r| match *r {
            Rule::Midpoint(a, b) => Some([a, b]),
            _ => None,
        })
    }

    fn extends(&self) -> impl Iterator<Item = [&'a str; 2]> {
        self.0.iter().filter_map(|r| match *r {
            Rule::Extend(a, b) => Some([a, b]),
            _ => None,
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Rule<'a> {
    Absolute(Position),
    Relative(&'a str, Delta),
    Midpoint(&'a str, &'a str),
    Extend(&'a str, &'a str),
}

impl<'a> Rule<'a> {
    fn normalize(self) -> Self {
        match self {
            Rule::Midpoint(a, b) => {
                let [a, b] = cmp::minmax(a, b);
                Rule::Midpoint(a, b)
            }
            r => r,
        }
    }

    fn is_zero_delta(self) -> bool {
        matches!(self, Rule::Relative(_, Delta::ZERO))
    }
}

#[derive(Default)]
struct Aliases<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Aliases<'a> {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn add(&mut self, a: &'a str, b: &'a str) {
        if a == b {
            return;
        }

        let [a, b] = cmp::minmax(a, b);
        let old = self.0.insert(b, a);

        if let Some(old) = old {
            self.add(old, a);
        }
    }

    fn get(&self, k: &'a str) -> &'a str {
        let Some(&v) = self.0.get(k) else { return k };
        self.resolve(v)
    }

    fn resolve(&self, mut v: &'a str) -> &'a str {
        while let Some(next_v) = self.0.get(v) {
            v = next_v;
        }
        v
    }

    #[allow(dead_code)]
    fn dump(&self) {
        for (&k, &v) in &self.0 {
            let v = self.resolve(v);
            eprintln!("{k:<6} => {v:<6}");
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Position(Pair);

impl Position {
    fn midpoint(a: Position, b: Position) -> Option<Position> {
        pairwise_average_checked(a.0, b.0).map(Self)
    }

    fn extend(edge: Position, mid: Position) -> Position {
        mid + (mid - edge)
    }
}

impl ops::Add<Delta> for Position {
    type Output = Position;

    fn add(self, rhs: Delta) -> Self::Output {
        Self(pairwise_add(self.0, rhs.0))
    }
}

impl ops::Sub for Position {
    type Output = Delta;

    fn sub(self, rhs: Self) -> Self::Output {
        Delta(pairwise_sub(self.0, rhs.0))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Delta(Pair);

impl Delta {
    const ZERO: Self = Self([0; 2]);

    fn is_zero(self) -> bool {
        self == Self::ZERO
    }

    fn average(d1: Delta, d2: Delta) -> Delta {
        Self(pairwise_average(d1.0, d2.0))
    }
}

impl ops::Neg for Delta {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self(self.0.map(|d| d.neg()))
    }
}

impl ops::Add for Delta {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(pairwise_add(self.0, rhs.0))
    }
}

impl ops::Sub for Delta {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self + -rhs
    }
}

type Pair = [i32; 2];

fn pairwise_add(a: Pair, b: Pair) -> Pair {
    array::from_fn(|i| a[i] + b[i])
}

fn pairwise_sub(a: Pair, b: Pair) -> Pair {
    array::from_fn(|i| a[i] - b[i])
}

#[track_caller]
fn pairwise_average(a: Pair, b: Pair) -> Pair {
    let Some(a) = pairwise_average_checked(a, b) else {
        panic!("Cannot divide odd by two: {a:?} + {b:?}");
    };
    a
}

fn pairwise_average_checked(a: Pair, b: Pair) -> Option<Pair> {
    let s = pairwise_add(a, b);
    s.iter().all(|s| s % 2 == 0).then(|| s.map(|p| p / 2))
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part1() {
        let mut solver = Solver::new(EXAMPLE);
        assert_eq!(Position([10185, 13797]), solver.solve("SHOVEL"));
    }

    #[test]
    fn sequential_relative_compression() {
        use Rule::*;

        let mut rules = Rules::default();
        rules.add("a", Relative("b", Delta([1, 2])));
        rules.add("b", Relative("c", Delta([3, 4])));
        rules.add("c", Relative("d", Delta([5, 6])));
        iterate_to_fixpoint(&mut rules);

        let r = rules.0.get("a").unwrap().relatives().collect_vec();

        assert!(r.contains(&("c", Delta([4, 6]))));
        assert!(r.contains(&("d", Delta([9, 12]))));
    }

    #[test]
    fn diamond_relative() {
        use Rule::*;

        let mut rules = Rules::default();
        rules.add("a", Midpoint("b", "m"));
        rules.add("b", Relative("c", Delta([10, -10])));
        rules.add("m", Relative("n", Delta([-20, 4])));
        rules.add("x", Midpoint("c", "n"));
        iterate_to_fixpoint(&mut rules);

        let r = rules.0.get("x").unwrap().relatives().collect_vec();

        assert!(r.contains(&("a", Delta([5, 3]))));
    }
}
