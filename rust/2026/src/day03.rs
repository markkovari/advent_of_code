use anyhow::Result;
use aoc_common::Solution;

pub struct Day03;

const TREE: char = '#';

/// The grid's border read clockwise from the top-left corner:
/// top row → right column → bottom row (reversed) → left column (upwards).
pub fn get_outer_line(input: Vec<Vec<String>>) -> String {
    let rows = input.len();
    let cols = input.first().map_or(0, |row| row.len());
    if rows == 0 || cols == 0 {
        return String::new();
    }

    let mut line = String::new();
    for c in 0..cols {
        line.push_str(&input[0][c]);
    }
    for r in 1..rows {
        line.push_str(&input[r][cols - 1]);
    }
    // a single row has no separate bottom edge, a single column no separate left edge
    if rows > 1 {
        for c in (0..cols - 1).rev() {
            line.push_str(&input[rows - 1][c]);
        }
    }
    if cols > 1 {
        for r in (1..rows - 1).rev() {
            line.push_str(&input[r][0]);
        }
    }
    line
}

pub fn check_if_square_tree(input: String, size: usize) -> bool {
    check_if_square_tree_with_offset(input, size,0)
}

pub fn check_if_square_tree_rotation(input: String, size: usize) -> usize {
    let mut rotated_square_count =0;
    // offset size-1 lands on the same corners as offset 0, so stop before it
    for i in 0..size.saturating_sub(1) {
        if check_if_square_tree_with_offset(input.clone(), size,i){
            rotated_square_count += 1;
        }
    }
    rotated_square_count
}

pub fn check_if_square_tree_with_offset(input: String, size: usize, offset:usize) -> bool {
    if size == 1 {
        return input.starts_with(TREE); // step_by(0) would panic
    }
    // corners sit at offset, offset + (size-1), offset + 2*(size-1), offset + 3*(size-1)
    input.chars().skip(offset).step_by(size - 1).take(4).all(|c| c == TREE)
}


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

        let mut squares = 0;
        for i in 0..rows {
            let cols = grid[i].len();
            for j in 0..cols {
                // every bounding square with its top-left corner at (i, j) that still fits
                for size in 2..=(rows - i).min(cols - j) {
                    let sub: Vec<Vec<String>> = grid[i..i + size]
                        .iter()
                        .map(|r| r[j..j + size].iter().map(|&b| (b as char).to_string()).collect())
                        .collect();
                    squares += check_if_square_tree_rotation(get_outer_line(sub), size);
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
    fn square_corners() {
        assert!(check_if_square_tree("#..#..#..#..".to_string(), 4));
        assert!(!check_if_square_tree("#..#..#.....".to_string(), 4));
        assert!(check_if_square_tree("#".to_string(), 1));
        assert!(!check_if_square_tree(".".to_string(), 1));
    }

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
