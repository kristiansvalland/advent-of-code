//! Day 5 2026 Advent of code solution

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{is_not, tag},
    character::complete::{char, space1, usize},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{delimited, preceded},
};
use tracing::debug;

#[derive(Debug, Clone)]
enum Command {
    Digit(usize),
    Mult(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

impl Command {
    /// Apply self to value to find next number.
    fn next(&self, mut value: usize) -> Option<usize> {
        use Command::{Backspace, Digit, Divide, Mult, Oct, Replace};
        let checked: Option<usize> = match self {
            Digit(d) => (value.checked_mul(10)?).checked_add(*d),
            Mult(d) => value.checked_mul(*d),
            Divide(d) => value.checked_div(*d),
            Replace(f, t) => {
                // replace all digits f for t
                if value == 0 {
                    return Some(if *f == 0 { *t } else { 0 });
                }
                let (mut out, mut place) = (0usize, 1usize);
                while value > 0 {
                    let d = value % 10;
                    let d = if d == *f { *t } else { d };
                    out = out.checked_add(d.checked_mul(place)?)?;
                    value /= 10;
                    if value > 0 {
                        place = place.checked_mul(10)?;
                    }
                }
                Some(out)
            }
            Oct => {
                // Convert to octal representation, yet interpreted as in 10-base still
                let mut ret = 0usize;
                let mut n = 1usize;
                while value > 0 {
                    ret = ret.checked_add((value % 8).checked_mul(n)?)?;
                    value /= 8;
                    n = n.checked_mul(10)?;
                }

                Some(ret)
            }
            Backspace => value.checked_div(10),
        };

        checked
    }
}

fn digit(input: &str) -> IResult<&str, Command> {
    let (rest, digit) = all_consuming(usize).parse(input)?;
    if digit > 9 {
        return Err(nom::Err::Failure(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Digit,
        )));
    }
    Ok((rest, Command::Digit(digit)))
}

fn mult(input: &str) -> IResult<&str, Command> {
    let (rest, digit) = all_consuming(preceded(char('*'), usize)).parse(input)?;
    Ok((rest, Command::Mult(digit)))
}

fn div(input: &str) -> IResult<&str, Command> {
    let (rest, digit) = all_consuming(preceded(char('/'), usize)).parse(input)?;
    Ok((rest, Command::Divide(digit)))
}

fn repl(input: &str) -> IResult<&str, Command> {
    let (rest, (first, _, second)) = all_consuming((usize, tag("->"), usize)).parse(input)?;
    if first > 9 || second > 9 {
        return Err(nom::Err::Failure(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Digit,
        )));
    }

    Ok((rest, Command::Replace(first, second)))
}
fn oct(input: &str) -> IResult<&str, Command> {
    let (rest, _) = all_consuming(tag("oct")).parse(input)?;
    Ok((rest, Command::Oct))
}
fn bksp(input: &str) -> IResult<&str, Command> {
    let (rest, _) = all_consuming(tag("bksp")).parse(input)?;
    Ok((rest, Command::Backspace))
}

fn command_parser(button_str: &str) -> IResult<&str, Command> {
    let (rest, inner) = delimited(char('['), is_not("]"), char(']')).parse(button_str)?;
    let (_, command) = all_consuming(alt((digit, mult, div, repl, oct, bksp))).parse(inner)?;
    Ok((rest, command))
}

#[allow(clippy::redundant_closure_for_method_calls)]
fn parse(input: &str) -> Result<Vec<Command>> {
    let input = input.trim();
    let (_, x) = all_consuming(separated_list1(space1, command_parser))
        .parse(input)
        .map_err(|e| e.to_owned())?;
    Ok(x)
}

/// Solves part 1 and 2 using breadth-first search (BFS).
///
/// Assuming a command vocabulary (buttons available) of `vocabulary`, and limited to a depth `max_depth` (None implies unbounded) and constrained
/// to values of at most `bounded` (None implies unbounded), find all the reachable values by applying a command,
/// starting with the open set of [0].
fn bfs_values_bounded(
    vocabulary: &[Command],
    max_depth: Option<usize>,
    bounded: Option<usize>,
) -> BTreeMap<usize, Vec<Command>> {
    let mut seen: BTreeMap<usize, Vec<Command>> = BTreeMap::new();
    let mut open: BTreeSet<usize> = BTreeSet::new();
    seen.insert(0, Vec::new());
    open.insert(0);
    let mut steps = 0;
    while !open.is_empty() && max_depth.is_none_or(|m| m > steps) {
        steps += 1;
        let mut frontier = std::mem::take(&mut open);
        while let Some(current) = frontier.pop_first() {
            let current_path: Vec<Command> = seen.get(&current).unwrap().clone();
            for cmd in vocabulary {
                let next = cmd.next(current).expect("no overflow");
                if bounded.is_some_and(|b| b < next) || seen.contains_key(&next) {
                    continue;
                }
                let path = current_path.iter().chain([cmd]).cloned().collect();
                seen.insert(next, path);
                open.insert(next);
            }
        }
    }
    seen
}

fn part1(input: &str) -> Result<usize> {
    let vocabulary = parse(input)?;
    let paths = bfs_values_bounded(&vocabulary, Some(3), None);
    debug!(?paths, "searched paths");
    let sum = paths.keys().sum();
    Ok(sum)
}

fn part2(input: &str) -> Result<usize> {
    let vocabulary = parse(input)?;
    let paths = bfs_values_bounded(&vocabulary, None, Some(9999));
    debug!(?paths, "searched paths");
    let sum = paths.keys().sum();
    Ok(sum)
}

fn main() -> Result<()> {
    common::run(2026, 5, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 4_268);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, 35_332_647);
        Ok(())
    }
}
