use anyhow::Result;
use aoc_common::Solution;

pub struct Day02;

impl Solution for Day02 {
    fn year(&self) -> u32 {
        2021
    }
    fn day(&self) -> u32 {
        2
    }

    fn part1(&self, input: &str) -> Result<String> {
        let (x, depth) = input.lines().fold((0, 0), |(x, depth), line| {
            let parts: Vec<&str> = line.split(' ').collect();
            let d = parts[0].chars().next().unwrap();
            let w: i32 = parts[1].parse().unwrap();
            match d {
                'f' => (x + w, depth),
                'u' => (x, depth - w),
                'd' => (x, depth + w),
                _ => (x, depth),
            }
        });
        Ok((x * depth).to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let (x, y, _) = input.lines().fold((0, 0, 0), |(px, py, aim), line| {
            let parts: Vec<&str> = line.split(' ').collect();
            let d = parts[0].chars().next().unwrap();
            let w: i32 = parts[1].parse().unwrap();
            match d {
                'f' => (px + w, py + aim * w, aim),
                'u' => (px, py, aim - w),
                'd' => (px, py, aim + w),
                _ => (px, py, aim),
            }
        });
        Ok((x * y).to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn examples() {
        let input = "forward 5\ndown 5\nforward 8\nup 3\ndown 8\nforward 2";
        assert_eq!(Day02.part1(input).unwrap(), "150");
        assert_eq!(Day02.part2(input).unwrap(), "900");
    }
}

aoc_common::aoc_test!(Day02);
