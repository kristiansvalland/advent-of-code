//! Day 7 2026 Advent of code solution

use std::{collections::HashMap, fmt::Display};

use anyhow::{Result, anyhow};
use common::{cartesian::Vector2D, gaussian};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, i64, newline},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};
use tracing::debug;

fn main() -> Result<()> {
    common::run(2026, 7, part1, part2)?;
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Instruction<K> {
    Fixed(Vector2D<i64>),
    Relative(K, Vector2D<i64>),
    Between(K, K),
}
impl<K: Display> Display for Instruction<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Between(l, r) => write!(f, "between {l} and {r}"),
            Instruction::Fixed(c) => write!(f, "at {c}"),
            Instruction::Relative(r, c) => write!(f, "{c} from {r}"),
        }
    }
}

fn vector2d(input: &str) -> IResult<&str, Vector2D<i64>> {
    separated_pair(i64, tag(","), i64)
        .map(|(x, y)| Vector2D::new(x, y))
        .parse(input)
}

fn instruction(input: &str) -> IResult<&str, Instruction<&str>> {
    alt((
        // at 17,161
        preceded(tag("at "), vector2d).map(Instruction::Fixed),
        // +17,-161 from A
        separated_pair(vector2d, tag(" from "), alpha1).map(|(v, k)| Instruction::Relative(k, v)),
        // between F and C
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        )
        .map(|(l, r)| Instruction::Between(l, r)),
    ))
    .parse(input)
}

// SHOVEL is between F and C
fn parse_instructions(input: &str) -> Result<Vec<(&str, Instruction<&str>)>> {
    let line = separated_pair(alpha1, tag(" is "), instruction);
    let (_, lines) = all_consuming(separated_list1(newline, line))
        .parse(input)
        .map_err(|e| e.to_owned())?;
    Ok(lines)
}

fn value_at(graph: &HashMap<&str, Instruction<&str>>, at: &str) -> Result<Vector2D<i64>> {
    let inst = graph.get(at).ok_or(anyhow!("missing node at {at}"))?;
    Ok(match inst {
        Instruction::Fixed(c) => *c,
        Instruction::Between(l, r) => (value_at(graph, l)? + value_at(graph, r)?) / 2,
        Instruction::Relative(k, c) => value_at(graph, k)? + *c,
    })
}

fn value_at_gaussian_elimination(
    graph: &Vec<(&str, Instruction<&str>)>,
    at: &str,
) -> Option<Vector2D<f32>> {
    use common::gaussian::Equation;
    let equation_iterator = graph.iter().map(|(main_coeff_key, inst)| match inst {
        Instruction::Fixed(pos) => Equation {
            coefficients: [(*main_coeff_key, 1.0)].into(),
            pos: pos.map(|x| x as f32),
        },
        Instruction::Relative(from_coeff_key, vector) => Equation {
            // main_coeff = from_coeff + vector => main_coeff - from_coeff = vector
            coefficients: [(*main_coeff_key, 1.0), (*from_coeff_key, -1.0)].into(),
            pos: vector.map(|x| x as f32),
        },
        Instruction::Between(a, b) => Equation {
            // main_coeff = (a + b)/2 => 2 * main_coeff - a - b = 0
            coefficients: [(*main_coeff_key, 2.0), (*a, -1.0), (*b, -1.0)].into(),
            pos: Vector2D::new(0.0, 0.0),
        },
    });

    gaussian::elimination(equation_iterator, at)
}

fn part1(input: &str) -> Result<Vector2D<i64>> {
    let graph = parse_instructions(input)?.into_iter().collect();
    let answer = value_at(&graph, "SHOVEL")?;
    Ok(answer)
}

fn part2(input: &str) -> Result<Vector2D<f32>> {
    let instructions = parse_instructions(input)?;
    for l in &instructions {
        debug!(key = l.0, instruction = %l.1, "instruction");
    }
    let answer = value_at_gaussian_elimination(&instructions, "X");
    answer.ok_or(anyhow!("key {} does not have a solution", "X"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, Vector2D::new(10185, 13797));
        Ok(())
    }

    // TODO: the example input has no good input for part 2
    // #[test]
    // fn part2_example() -> Result<()> {
    //     assert_eq!(part2(EXAMPLE)?, Vector2D::new(0., 0.));
    //     Ok(())
    // }
}
