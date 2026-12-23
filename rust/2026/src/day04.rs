use crate::color::Color;
use anyhow::Result;
use aoc_common::Solution;

pub struct Day04;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Known(Color),
    Unknown,
}

impl TryFrom<char> for Cell {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self> {
        Ok(match value {
            '?' => Cell::Unknown,
            color => Cell::Known(Color::try_from(color)?),
        })
    }
}

fn parse_barcodes(input: &str) -> Result<Vec<Vec<Cell>>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().map(Cell::try_from).collect())
        .collect()
}

/// Position `i` is printed by instruction `i % instruction_count`, so every
/// instruction must be asked for at most one known color.
fn can_be_printed_with(barcode: &[Cell], instruction_count: usize) -> bool {
    let mut color_of_instruction: Vec<Option<Color>> = vec![None; instruction_count];
    for (position, cell) in barcode.iter().enumerate() {
        let Cell::Known(color) = *cell else { continue };
        let slot = &mut color_of_instruction[position % instruction_count];
        match *slot {
            None => *slot = Some(color),
            Some(chosen) if chosen != color => return false,
            Some(_) => {}
        }
    }
    true
}

/// Not monotonic (a count can fail after a smaller one fits), so scan upward.
fn fewest_instructions_for(barcode: &[Cell]) -> usize {
    (1..=barcode.len())
        .find(|&count| can_be_printed_with(barcode, count))
        .expect("count = barcode length always fits")
}

impl Solution for Day04 {
    fn year(&self) -> u32 {
        2026
    }
    fn day(&self) -> u32 {
        4
    }

    fn part1(&self, input: &str) -> Result<String> {
        let total: usize = parse_barcodes(input)?
            .iter()
            .map(|barcode| fewest_instructions_for(barcode))
            .sum();
        Ok(total.to_string())
    }

    /// The lines are really one barcode split by stray newlines.
    fn part2(&self, input: &str) -> Result<String> {
        let barcode = parse_barcodes(input)?.concat();
        Ok(fewest_instructions_for(&barcode).to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn part1_example() {
        assert_eq!(Day04.part1(EXAMPLE).unwrap(), "16");
    }

    #[test]
    fn each_example_barcode() {
        let want = [3, 2, 5, 4, 1, 1];
        for (barcode, want) in parse_barcodes(EXAMPLE).unwrap().iter().zip(want) {
            assert_eq!(fewest_instructions_for(barcode), want);
        }
    }

    #[test]
    fn part2_example() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(Day04.part2(input).unwrap(), "16");
    }

    #[test]
    fn rejects_unknown_character() {
        assert!(Day04.part1("rgx").is_err());
    }
}

aoc_common::aoc_test!(Day04);
