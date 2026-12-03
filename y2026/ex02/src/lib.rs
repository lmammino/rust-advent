use std::collections::HashMap;

fn solve(input: &str) -> usize {
    let mut iter = "roygbv".chars().cycle();
    let mut steps = 0;

    // polls initial position
    let _ = iter.next().unwrap();

    for needle in input.chars() {
        let mut current = iter.next().unwrap();
        steps += 1;
        while needle != current {
            current = iter.next().unwrap();
            steps += 1;
        }
    }

    steps
}

pub fn part1(input: &str) -> usize {
    solve(input)
}

pub fn part2(input: &str) -> usize {
    let weights = HashMap::from([('r', 5), ('v', 4), ('b', 3), ('g', 2), ('y', 1), ('o', 0)]);
    let mut sorted_input: Vec<char> = input.chars().collect();
    sorted_input.sort_by(|a, b| weights.get(b).unwrap().cmp(weights.get(a).unwrap()));
    let sorted_input: String = sorted_input.iter().collect();

    solve(&sorted_input)
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = include_str!("../input.txt");

    #[test]
    fn test_part1_example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 3930);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(part2("rybryb"), 32); // rrbbyy
        assert_eq!(part2("vrvbvg"), 33); // rvvvbg
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 6433);
    }
}
