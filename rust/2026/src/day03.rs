use anyhow::Result;
use aoc_common::Solution;

pub struct Day03;

const TREE: char = '#';

impl Solution for Day03 {
    fn year(&self) -> u32 {
        2026
    }
    fn day(&self) -> u32 {
        3
    }

    fn part1(&self, input: &str) -> Result<String> {
        let grid: Vec<&[u8]> = input.lines().map(|l| l.trim().as_bytes()).collect();
        let rows = grid.len();
        let tree = |r: usize, c: usize| grid[r][c] == TREE as u8;

        let mut squares = 0;
        for i in 0..rows {
            let cols = grid[i].len();
            for j in 0..cols {
                if !tree(i, j) {
                    continue; // a square needs a tree in its top-left corner
                }
                // d = side length - 1: the other corners are d steps right, down, and both
                for d in 1..(rows - i).min(cols - j) {
                    if tree(i, j + d) && tree(i + d, j) && tree(i + d, j + d) {
                        squares += 1;
                    }
                }
            }
        }
        Ok(squares.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let grid: Vec<&[u8]> = input.lines().map(|l| l.trim().as_bytes()).collect();
        let rows = grid.len();
        let tree = |r: usize, c: usize| grid[r][c] == TREE as u8;

        let mut squares = 0;
        for i in 0..rows {
            let cols = grid[i].len();
            for j in 0..cols {
                for d in 1..(rows - i).min(cols - j) {
                    // k = 0 is the straight square, k > 0 the rotated ones in this bounding square
                    for k in 0..d {
                        if tree(i, j + k) && tree(i + k, j + d) && tree(i + d, j + d - k) && tree(i + d - k, j) {
                            squares += 1;
                        }
                    }
                }
            }
        }
        Ok(squares.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = r#"#..#
.##.
.##.
#..#"#;
    const EXAMPLE_1: &str = r#"#...#
.....
..#.#
.....
#.#.#
"#;
    const EXAMPLE_2: &str = r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#;
    const EXAMPLE_3: &str = r#".##..
.##.#
.....
#.##.
..##."#;
    const EXAMPLE_4: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    const PART2_ONE_A: &str = r#"#...#
.....
.....
.....
#...#"#;
    const PART2_ONE_B: &str = r#".#...
....#
.....
#....
...#."#;
    const PART2_ONE_C: &str = r#"..#..
.....
#...#
.....
..#.."#;
    const PART2_ONE_D: &str = r#"....#..
.......
#......
.......
......#
.......
..#...."#;
    const PART2_SIX_A: &str = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#;
    const PART2_SIX_B: &str = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;
    const PART2_FIVE: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
    const PART2_FULL: &str = r#"#######
#######
#######
#######
#######
#######
#######"#;

    #[test]
    fn part1_example() {
        assert_eq!(Day03.part1(EXAMPLE).unwrap(), "2");
        assert_eq!(Day03.part1(EXAMPLE_1).unwrap(), "2");
        assert_eq!(Day03.part1(EXAMPLE_2).unwrap(), "2");
        assert_eq!(Day03.part1(EXAMPLE_3).unwrap(), "2");
        assert_eq!(Day03.part1(EXAMPLE_4).unwrap(), "5");
        assert_eq!(Day03.part1("#####\n#####\n#####\n#####\n#####").unwrap(), "30");
    }
    #[test]
    fn part2_example() {
        assert_eq!(Day03.part2(PART2_ONE_A).unwrap(), "1");
        assert_eq!(Day03.part2(PART2_ONE_B).unwrap(), "1");
        assert_eq!(Day03.part2(PART2_ONE_C).unwrap(), "1");
        assert_eq!(Day03.part2(PART2_ONE_D).unwrap(), "1");
        assert_eq!(Day03.part2(PART2_SIX_A).unwrap(), "6");
        assert_eq!(Day03.part2(PART2_SIX_B).unwrap(), "6");
        assert_eq!(Day03.part2(PART2_FIVE).unwrap(), "5");
        assert_eq!(Day03.part2(PART2_FULL).unwrap(), "196");
    }

}

aoc_common::aoc_test!(Day03);
