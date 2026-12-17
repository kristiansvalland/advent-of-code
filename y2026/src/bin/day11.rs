use anyhow::Result;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, i64, newline, space1},
    combinator::{cut, eof, opt},
    multi::separated_list1,
    sequence::{preceded, terminated},
};
use tracing::debug;

#[derive(Debug)]
enum Conditional {
    None,
    Some(Option<i64>, Option<i64>),
}

impl Conditional {
    fn eval(&self, value: i64) -> bool {
        match self {
            Self::None => true,
            Self::Some(lower, upper) => {
                lower.is_none_or(|lower| lower < value) && upper.is_none_or(|upper| value < upper)
            }
        }
    }
}

#[derive(Debug)]
struct Instruction {
    sign: i64,
    term: i64,
    conditional: Conditional,
}

impl Instruction {
    fn apply(&self, value: i64) -> i64 {
        if self.conditional.eval(value) {
            self.term + self.sign * value
        } else {
            value
        }
    }

    /// Inclusive range of inputs for which the conditional holds.
    fn active_range(&self) -> (i64, i64) {
        match self.conditional {
            Conditional::None => (i64::MIN, i64::MAX),
            Conditional::Some(lower, upper) => (
                lower.map_or(i64::MIN, |l| l + 1),
                upper.map_or(i64::MAX, |u| u - 1),
            ),
        }
    }

    /// All inclusive input intervals that map into the output interval `[lo, hi]`.
    fn previous_ranges(&self, (lo, hi): (i64, i64)) -> Vec<(i64, i64)> {
        let (a, b) = self.active_range();
        let mut ret = Vec::new();
        // inputs outside the active range propagate unchanged
        if a > i64::MIN && lo <= hi.min(a - 1) {
            ret.push((lo, hi.min(a - 1)));
        }
        if b < i64::MAX && lo.max(b + 1) <= hi {
            ret.push((lo.max(b + 1), hi));
        }
        // inputs inside the active range are transformed
        let (p_lo, p_hi) = if self.sign == 1 {
            (lo - self.term, hi - self.term)
        } else {
            (self.term - hi, self.term - lo)
        };
        let (p_lo, p_hi) = (p_lo.max(a), p_hi.min(b));
        if p_lo <= p_hi {
            ret.push((p_lo, p_hi));
        }
        ret
    }
}

/// Sorts and combines overlapping or adjacent inclusive intervals.
fn merge_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(ranges.len());
    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some((_, last_hi)) if lo <= *last_hi + 1 => *last_hi = (*last_hi).max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

fn parse_conditional(input: &str) -> IResult<&str, Conditional> {
    let (input, _) = preceded(space1, tag("if acc ")).parse(input)?;
    let (input, comparator) = cut(alt((char('>'), char('<')))).parse(input)?;
    let (input, boundary) = preceded(space1, i64).parse(input)?;
    let cond = match comparator {
        '>' => Conditional::Some(Some(boundary), None), // inclusive
        '<' => Conditional::Some(None, Some(boundary)), // exclusive
        _ => unreachable!("already verified to be one of < and >"),
    };
    Ok((input, cond))
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = cut(tag("acc = ")).parse(input)?;
    let (input, (sign, term)) = cut(alt((
        (tag("acc + "), i64).map(|(_, term)| (1i64, term)),
        (i64, tag(" - acc")).map(|(term, _)| (-1i64, term)),
    )))
    .parse(input)?;

    let (input, cond) = opt(parse_conditional).parse(input)?;
    let conditional = cond.unwrap_or(Conditional::None);

    Ok((
        input,
        Instruction {
            sign,
            term,
            conditional,
        },
    ))
}

fn parse_input(input: &str) -> Result<Vec<Instruction>> {
    let (_, instructions) = terminated(separated_list1(newline, parse_instruction), eof)
        .parse(input)
        .map_err(|e| e.to_owned())?;
    Ok(instructions)
}

fn search_program(instructions: &[Instruction], output: i64) -> Vec<(i64, i64)> {
    let mut ranges = vec![(output, output)];
    for (idx, inst) in instructions.iter().rev().enumerate() {
        debug!(
            idx,
            N = instructions.len(),
            ranges = ranges.len(),
            "progress"
        );
        let prev = ranges
            .iter()
            .flat_map(|&range| inst.previous_ranges(range))
            .collect();
        ranges = merge_ranges(prev);
    }
    ranges
}

fn run_program(instructions: &Vec<Instruction>, mut input: i64) -> i64 {
    for instruction in instructions {
        input = instruction.apply(input);
    }
    input
}

fn part1(input: &str) -> Result<i64> {
    let instructions = parse_input(input)?;
    debug!(?instructions, "parsed input");
    Ok(run_program(&instructions, 2026))
}

fn part2(input: &str) -> Result<i64> {
    let instructions = parse_input(input)?;
    let location_ids = search_program(&instructions, 2026);
    Ok(location_ids.iter().map(|(lo, hi)| hi - lo + 1).sum())
}

fn main() -> Result<()> {
    common::run(2026, 11, part1, part2)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 3545);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, 40);
        Ok(())
    }
}
