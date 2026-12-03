use std::cmp::Reverse;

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

fn weight(c: char) -> u8 {
    // Greedy ordering: the longest possible move is always 6, going to the
    // same color the robot is already on. So, starting on red, we first use up
    // every `r`. When those run out, the next-best move from red is the color
    // just *before* red in the cycle (`v`, distance 5). Once on violet, we use
    // up every `v` (distance 6 each), then move to the color just before violet
    // (`b`), and so on. If a color is missing from the program, its group is
    // just empty: the next-furthest move is the next color back in the cycle.
    //
    // The optimal program is therefore every instruction grouped by color,
    // with the groups in the order you get by walking the `roygbv` cycle
    // backwards from red: r -> v -> b -> g -> y -> o. The weights simply encode
    // that order, so sorting by descending weight produces the rearranged
    // program.
    match c {
        'r' => 5,
        'v' => 4,
        'b' => 3,
        'g' => 2,
        'y' => 1,
        'o' => 0,
        other => unreachable!("unsupported char {other}"),
    }
}

pub fn part1(input: &str) -> usize {
    solve(input.trim())
}

pub fn part2(input: &str) -> usize {
    let mut sorted_input: Vec<char> = input.trim().chars().collect();
    sorted_input.sort_unstable_by_key(|&c| Reverse(weight(c)));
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
