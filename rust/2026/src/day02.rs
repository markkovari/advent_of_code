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

impl Solution for Day02 {
    fn year(&self) -> u32 {
        2026
    }
    fn day(&self) -> u32 {
        2
    }

    fn part1(&self, input: &str) -> Result<String> {
        let colors = input.trim().chars().map(Waypoints::try_from).collect::<Result<Vec<_>>>()?;
        let (_, total) = colors.iter().fold((0usize, 0usize), |(cur, total), &next| {
            let next = next as usize;
            // always move forward 1..=6, so same color costs a full lap
            let dist = (next + 6 - cur - 1) % 6 + 1;
            (next, total + dist)
        });
        Ok(total.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut counts = [0usize; 6];
        for c in input.trim().chars() {
            counts[Waypoints::try_from(c)? as usize] += 1;
        }
        let (mut cur, mut total) = (0usize, 0usize);
        for _ in 0..counts.iter().sum::<usize>() {
            // farthest first: same color (6), then the one just behind (5), ...
            let (k, next) = (0..6)
                .map(|k| (k, (cur + 6 - k) % 6))
                .find(|&(_, c)| counts[c] > 0)
                .expect("loop runs once per remaining instruction");
            counts[next] -= 1;
            total += 6 - k;
            cur = next;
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
