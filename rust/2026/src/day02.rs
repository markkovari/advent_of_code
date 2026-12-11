use anyhow::Result;
use aoc_common::Solution;


pub struct Day02;

#[derive(Clone, Copy)]
pub enum Waypoints {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoints {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            'r' => Ok(Waypoints::Red),
            'o' => Ok(Waypoints::Orange),
            'y' => Ok(Waypoints::Yellow),
            'g' => Ok(Waypoints::Green),
            'b' => Ok(Waypoints::Blue),
            'v' => Ok(Waypoints::Violet),
            _ => anyhow::bail!("color cannot exist here: {value:?}"),
        }
    }
}

/// Steps forward from color `from` to the next waypoint of color `to`: 1..=6,
/// so going to the same color is a full lap of 6.
fn distance(from: usize, to: usize) -> usize {
    (to + 6 - from - 1) % 6 + 1
}

impl Solution for Day02 {
    fn year(&self) -> u32 {
        2026
    }
    fn day(&self) -> u32 {
        2
    }

    fn part1(&self, input: &str) -> Result<String> {
        let mut current = Waypoints::Red as usize;
        let mut total = 0;
        for c in input.trim().chars() {
            let next = Waypoints::try_from(c)? as usize;
            total += distance(current, next);
            current = next;
        }
        Ok(total.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut counts = [0usize; 6];
        for c in input.trim().chars() {
            counts[Waypoints::try_from(c)? as usize] += 1;
        }

        let mut current = Waypoints::Red as usize;
        let mut total = 0;
        let instructions: usize = counts.iter().sum();
        for _ in 0..instructions {
            // try the longest move first (6 = a full lap), then 5, 4, ...
            let dist = (1..=6)
                .rev()
                .find(|d| counts[(current + d) % 6] > 0)
                .expect("an instruction is left on every iteration");
            current = (current + dist) % 6;
            counts[current] -= 1;
            total += dist;
        }
        Ok(total.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &'static str = r#"obbvb"#;
    const EXAMPLE_1: &'static str = r#"roygbv"#;
    const EXAMPLE_2: &'static str = r#"vbgyor"#;
    const EXAMPLE_3: &'static str = r#"vvvvvv"#;

    #[test]
    fn part1_example() {
        assert_eq!(Day02.part1(EXAMPLE).unwrap(), "16");
        assert_eq!(Day02.part1(EXAMPLE_1).unwrap(), "11");
        assert_eq!(Day02.part1(EXAMPLE_2).unwrap(), "30");
        assert_eq!(Day02.part1(EXAMPLE_3).unwrap(), "35");
    }
    #[test]
    fn part2_example() {
        assert_eq!(Day02.part2("rybryb").unwrap(), "32");
        assert_eq!(Day02.part2("vrvbvg").unwrap(), "33");
        assert_eq!(Day02.part2("groovyyoyo").unwrap(), "55");
        assert_eq!(Day02.part2("roygbvroygbvroygbv").unwrap(), "103");
    }
}

aoc_common::aoc_test!(Day02);
