use anyhow::{Result, anyhow};
use tracing::debug;
fn main() -> Result<()> {
    common::run(2026, 2, part1, part2)
}

fn parse_program(input: &str) -> Result<Vec<usize>> {
    input
        .chars()
        .map(|c| match c {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => Err(anyhow!("unknown char")),
        })
        .collect::<Result<Vec<usize>, anyhow::Error>>()
}

// Compute the overall distance traveled given a starting position and program.
// start is the color-index of the current position before the program starts.
// program is a slice containing the instructions with r = 0, o = 1 and so on.
fn distance_traveled(start: usize, program: &[usize]) -> usize {
    program.iter().fold(start, |position, next| {
        let r = position % 6;
        if *next <= r {
            position + 6 + next - r
        } else {
            position + next - r
        }
    }) - start
}

fn part1(input: &str) -> Result<usize> {
    let program = parse_program(input)?;
    Ok(distance_traveled(0, &program))
}

fn rearrange_program(program: &[usize]) -> Vec<usize> {
    let mut ret: Vec<usize> = program.into();
    ret.sort_by(|l, r| ((r + 6 - 1) % 6).cmp(&((l + 6 - 1) % 6)));

    return ret;
}

fn part2(input: &str) -> Result<usize> {
    let program = parse_program(input)?;
    debug!(?program);
    let rearranged_program = rearrange_program(&program);
    debug!(?rearranged_program);
    Ok(distance_traveled(0, &rearranged_program))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "roygbv";
    const EXAMPLE_2: &str = "vbgyor";
    const EXAMPLE_3: &str = "vvvvvv";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 11);
        assert_eq!(part1(EXAMPLE_2)?, 30);
        assert_eq!(part1(EXAMPLE_3)?, 35);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2("vrvbvg")?, 33);
        assert_eq!(part2("groovyyoyo")?, 55);
        assert_eq!(part2("roygbvroygbvroygbv")?, 103);
        Ok(())
    }
}
