use anyhow::{Context, Result, anyhow};
use aoc_common::Solution;
use nom::{
    IResult,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, digit1, multispace1, u64},
    combinator::{all_consuming, map, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::collections::HashSet;

pub struct Day05;

#[derive(Clone, PartialEq, Eq, Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

fn button(input: &str) -> IResult<&str, Button> {
    let label = alt((
        value(Button::Octal, tag("oct")),
        value(Button::Backspace, tag("bksp")),
        map(preceded(char('*'), u64), Button::Multiply),
        map(preceded(char('/'), u64), Button::Divide),
        // Before Append, which would also match the leading digits of `1->9`.
        map(
            separated_pair(digit1, tag("->"), digit1),
            |(from, to): (&str, &str)| Button::Replace(from.to_string(), to.to_string()),
        ),
        map(u64, Button::Append),
    ));
    delimited(char('['), label, char(']'))(input)
}

fn parse_buttons(input: &str) -> Result<Vec<Button>> {
    let (_, buttons) = all_consuming(separated_list1(multispace1, button))(input.trim())
        .map_err(|e| anyhow!("invalid buttons: {e}"))?;
    Ok(buttons)
}

fn press(button: &Button, screen: u64) -> Result<u64> {
    // Going through a number drops leading zeros: "033" is 33 and "000" is 0.
    let from_digits = |digits: String| digits.parse().ok();
    match button {
        Button::Append(n) => from_digits(format!("{screen}{n}")),
        Button::Multiply(n) => screen.checked_mul(*n),
        Button::Divide(n) => screen.checked_div(*n),
        Button::Replace(from, to) => from_digits(screen.to_string().replace(from, to)),
        Button::Octal => from_digits(format!("{screen:o}")),
        Button::Backspace => Some(screen / 10),
    }
    .with_context(|| format!("cannot press {button:?} on {screen}"))
}

/// Every number that can be on the screen after at most `max_presses`, from 0.
/// A press that would exceed `max_screen` does nothing.
fn reachable(buttons: &[Button], max_presses: usize, max_screen: u64) -> Result<HashSet<u64>> {
    let mut seen = HashSet::from([0]);
    let mut newest = vec![0];
    for _ in 0..max_presses {
        if newest.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &screen in &newest {
            for button in buttons {
                let result = press(button, screen)?;
                if result <= max_screen && seen.insert(result) {
                    next.push(result);
                }
            }
        }
        newest = next;
    }
    Ok(seen)
}

impl Solution for Day05 {
    fn year(&self) -> u32 {
        2026
    }
    fn day(&self) -> u32 {
        5
    }

    fn part1(&self, input: &str) -> Result<String> {
        let numbers = reachable(&parse_buttons(input)?, 3, u64::MAX)?;
        Ok(numbers.iter().sum::<u64>().to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let numbers = reachable(&parse_buttons(input)?, usize::MAX, 9999)?;
        Ok(numbers.iter().sum::<u64>().to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn parses_every_button_kind() {
        let replace = Button::Replace("1".to_string(), "9".to_string());
        assert_eq!(
            parse_buttons(EXAMPLE).unwrap(),
            [
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                replace,
                Button::Octal,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn rejects_malformed_buttons() {
        for input in ["", "[", "[]", "[1->]", "[+3]", "[9] nope"] {
            assert!(parse_buttons(input).is_err(), "{input:?}");
        }
    }

    #[test]
    fn press_examples() {
        // Each row: a button, then the screen before and after each press.
        let cases: [(&str, &[u64]); 9] = [
            ("[3]", &[0, 3, 33]),
            ("[*11]", &[0, 0]),
            ("[*11]", &[123, 1353]),
            ("[/7]", &[118, 16, 2]),
            ("[1->8]", &[101, 808]),
            ("[0->8]", &[0, 8]),
            ("[1->0]", &[101, 0]),
            ("[oct]", &[123, 173, 255]),
            ("[bksp]", &[26, 2, 0, 0]),
        ];
        for (label, screens) in cases {
            let (_, button) = button(label).unwrap();
            for step in screens.windows(2) {
                let after = press(&button, step[0]).unwrap();
                assert_eq!(after, step[1], "{label} on {}", step[0]);
            }
        }
    }

    #[test]
    fn press_rejects_division_by_zero() {
        assert!(press(&Button::Divide(0), 5).is_err());
    }

    #[test]
    fn press_rejects_results_too_big_for_u64() {
        for label in ["[9]", "[*2]", "[1->99]", "[oct]"] {
            let (_, button) = button(label).unwrap();
            assert!(press(&button, u64::MAX).is_err(), "{label}");
        }
    }

    #[test]
    fn reachable_grows_with_each_press() {
        let buttons = parse_buttons(EXAMPLE).unwrap();
        for (max_presses, want) in [1, 2, 6, 22].into_iter().enumerate() {
            assert_eq!(
                reachable(&buttons, max_presses, u64::MAX).unwrap().len(),
                want
            );
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(Day05.part1(EXAMPLE).unwrap(), "4268");
    }

    #[test]
    fn press_past_the_screen_limit_does_nothing() {
        let buttons = parse_buttons("[4096] [*2]").unwrap();
        let numbers = reachable(&buttons, usize::MAX, 9999).unwrap();
        assert_eq!(numbers, HashSet::from([0, 4096, 8192]));
    }

    #[test]
    fn only_part2_has_the_screen_limit() {
        let all_three: u64 = 12345 + 1234512345 + 123451234512345;
        assert_eq!(Day05.part1("[12345]").unwrap(), all_three.to_string());
        assert_eq!(Day05.part2("[12345]").unwrap(), "0");
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day05.part2(EXAMPLE).unwrap(), "35332647");
    }
}

aoc_common::aoc_test!(Day05);
