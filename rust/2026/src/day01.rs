use anyhow::Result;
use aoc_common::Solution;
use std::collections::HashMap;

pub struct Day01;

impl Solution for Day01 {
    fn year(&self) -> u32 {
        2026
    }
    fn day(&self) -> u32 {
        1
    }

    fn part1(&self, input: &str) -> Result<String> {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for l in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            *counts.entry(l.parse::<u32>()?).or_default() += 1;
        }
        let mut by_freq: Vec<(u32, usize)> = counts.into_iter().collect();
        by_freq.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
        if by_freq.len() < 3 {
            anyhow::bail!("need at least 3 distinct numbers, got {}", by_freq.len());
        }
        let product: u64 = by_freq[..3].iter().map(|&(n, _)| n as u64).product();
        Ok(product.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for l in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            *counts.entry(l.parse::<u32>()?).or_default() += 1;
        }
        let mut by_freq: Vec<(u32, usize)> = counts.into_iter().collect();
        by_freq.sort_unstable_by_key(|a| a.1);
        if by_freq.len() < 3 {
            anyhow::bail!("need at least 3 distinct numbers, got {}", by_freq.len());
        }
        let product: u64 = by_freq[..3].iter().map(|&(n, _)| n as u64).product();
        Ok(product.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = r#"
57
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
76"#;

    #[test]
    fn part1_example() {
        assert_eq!(Day01.part1(EXAMPLE).unwrap(), "186276");
    }
    #[test]
    fn part2_example() {
        assert_eq!(Day01.part2(EXAMPLE).unwrap(), "193050");
    }
}

aoc_common::aoc_test!(Day01);
