#[derive(Clone, Debug, Eq, PartialEq)]
enum Cell {
    Tree,
    Empty,
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(c: char) -> Result<Cell, Self::Error> {
        match c {
            '.' => Ok(Cell::Empty),
            '#' => Ok(Cell::Tree),
            other => Err(format!("Invalid character {other}")),
        }
    }
}

impl Cell {
    fn is_tree(&self) -> bool {
        matches!(&self, Cell::Tree)
    }
}

#[derive(Debug, Clone)]
struct TreesMap {
    width: usize,
    height: usize,
    tiles: Vec<Vec<Cell>>,
}

impl TryFrom<&str> for TreesMap {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let height = value.lines().count();
        let width = value
            .lines()
            .next()
            .map(|line| line.chars().count())
            .unwrap_or_default();

        let mut tiles: Vec<Vec<Cell>> = Vec::with_capacity(height);

        for (line_idx, line) in value.lines().enumerate() {
            let mut row: Vec<Cell> = Vec::with_capacity(width);
            for (char_idx, char) in line.chars().enumerate() {
                if char_idx >= width {
                    return Err(format!("Inconsistent line length at line {line_idx}"));
                }
                let cell: Cell = char
                    .try_into()
                    .map_err(|s| format!("{s} in line {line_idx} char {char_idx}"))?;
                row.push(cell);
            }
            tiles.push(row);
        }

        Ok(TreesMap {
            width,
            height,
            tiles,
        })
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum CountSquaresMode {
    OnlyStraight,
    IncludeRotated,
}

impl TreesMap {
    pub fn cell(&self, row_idx: usize, col_idx: usize) -> Option<&Cell> {
        self.tiles.get(row_idx).and_then(|row| row.get(col_idx))
    }

    pub fn has_tree_at(&self, row_idx: usize, col_idx: usize) -> bool {
        self.cell(row_idx, col_idx).is_some_and(|c| c.is_tree())
    }

    pub fn count_squares(&self, mode: CountSquaresMode) -> usize {
        let mut count = 0;
        for (row_idx, row) in self.tiles.iter().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                // for each non empty cell we consider it the top-left corner of a potential
                // square and we try to verify if, for each possible square distance we find the other 3
                // corners. If we do we have found a square

                if cell.is_tree() {
                    let max_dist_x = self.width - col_idx - 1;
                    let max_dist_y = self.height - row_idx - 1;
                    let max_dist = max_dist_x.min(max_dist_y);

                    for delta in 1..=max_dist {
                        let other_corners = [
                            (row_idx, col_idx + delta),         // top-right corner
                            (row_idx + delta, col_idx),         // bottom-left corner
                            (row_idx + delta, col_idx + delta), // borrom-right corner
                        ];
                        let is_square = other_corners
                            .into_iter()
                            .all(|(row_idx, col_idx)| self.has_tree_at(row_idx, col_idx));
                        if is_square {
                            count += 1;
                        }
                    }

                    if mode == CountSquaresMode::IncludeRotated {
                        // To figure out the position of the rotated corners we need to take all the possible
                        // 2 distances of the current position from the left and the right edges: `dl` and `dr`
                        // then create triangles that walk from there using `dl` and `dr`
                        //
                        // A rotated square is described by two steps `a` and `b` taken from the
                        // top corner `T` (here `a = 2`, `b = 1`):
                        //
                        //     col:  c-1  c  c+1 c+2
                        //     r      .   T   .   .      T = (r,         c        )
                        //     r+1    .   .   .   R      R = (r + b,     c + a    )
                        //     r+2    L   .   .   .      L = (r + a,     c - b    )
                        //     r+3    .   .   B   .      B = (r + a + b, c + a - b)
                        //
                        // Each side is the hypotenuse of a right triangle with legs `a` and `b`:
                        //
                        //     right side (T -> R):        left side (T -> L):
                        //
                        //         T ── a ──┐                  ┌── b ── T
                        //          ╲       │                  │       ╱
                        //            ╲     b                  │     ╱
                        //              ╲   │                  a   ╱
                        //                ╲ │                  │ ╱
                        //                  R                  L
                        //
                        // so `a` can be at most `dr` (R must stay inside the right edge) and
                        // `b` can be at most `dl` (L must stay inside the left edge).
                        // B is then `a + b` rows below T, so that must fit within the height too.
                        // `b = 0` would be a straight square, which is already counted above.

                        let max_dr = self.width - col_idx - 1;
                        let max_dl = col_idx;
                        let max_dd = self.height - row_idx - 1;

                        for a in 1..=max_dr.min(max_dd) {
                            for b in 1..=max_dl.min(max_dd - a) {
                                let other_corners = [
                                    (row_idx + b, col_idx + a),         // right
                                    (row_idx + a, col_idx - b),         // left
                                    (row_idx + a + b, col_idx + a - b), // bottom
                                ];
                                let is_square = other_corners
                                    .into_iter()
                                    .all(|(row_idx, col_idx)| self.has_tree_at(row_idx, col_idx));
                                if is_square {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }

        count
    }
}

pub fn part1(input: &str) -> usize {
    let map: TreesMap = input.try_into().unwrap();
    map.count_squares(CountSquaresMode::OnlyStraight)
}

pub fn part2(input: &str) -> usize {
    let map: TreesMap = input.try_into().unwrap();
    map.count_squares(CountSquaresMode::IncludeRotated)
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = include_str!("../input.txt");

    #[test]
    fn test_part1_example_one_square() {
        let maps = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ];
        for map in maps {
            assert_eq!(part1(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn test_part1_example_two_squares() {
        let maps = [
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ];
        for map in maps {
            assert_eq!(part1(map), 2, "map:\n{map}");
        }
    }

    #[test]
    fn test_part1_example_five_squares() {
        let map = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        assert_eq!(part1(map), 5);
    }

    #[test]
    fn test_part1_example_thirty_squares() {
        let map = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(part1(map), 30);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 303);
    }

    #[test]
    fn test_part2_example_one_square() {
        let maps = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        ];
        for map in maps {
            assert_eq!(part2(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn test_part2_example_six_squares() {
        let maps = [
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        ];
        for map in maps {
            assert_eq!(part2(map), 6, "map:\n{map}");
        }
    }

    #[test]
    fn test_part2_example_five_squares() {
        let map = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        assert_eq!(part2(map), 5);
    }

    #[test]
    fn test_part2_example_196_squares() {
        let map = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        assert_eq!(part2(map), 196);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 1147);
    }
}
