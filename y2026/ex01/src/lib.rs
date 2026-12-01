use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Mode {
    HighestFirst,
    LowestFirst,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    value: u32,
    count: usize,
    mode: Mode,
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        let res = self.count.cmp(&other.count);
        match self.mode {
            Mode::HighestFirst => res,
            Mode::LowestFirst => res.reverse(),
        }
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve(input: &str, mode: Mode) -> u32 {
    let counts = input
        .trim()
        .lines()
        .map(|s| s.parse::<u32>().expect("Valid number"))
        .fold(HashMap::new(), |mut acc: HashMap<u32, usize>, curr| {
            *acc.entry(curr).or_default() += 1;
            acc
        })
        .into_iter()
        .map(|(value, count)| Entry {
            value,
            count,
            mode: mode.clone(),
        });

    let mut heap = BinaryHeap::from_iter(counts);

    (0..3).filter_map(|_| heap.pop()).map(|e| e.value).product()
}

pub fn part1(input: &str) -> u32 {
    solve(input, Mode::HighestFirst)
}

pub fn part2(input: &str) -> u32 {
    solve(input, Mode::LowestFirst)
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = include_str!("../input.txt");
    const EXAMPLE_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE_INPUT), 186276);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 60660620);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(part2(EXAMPLE_INPUT), 193050);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 506810304);
    }
}
