//! Day 4 2026 Advent of code solution

use anyhow::Result;
use tracing::{debug, info};

fn main() -> Result<()> {
    common::run(2026, 4, part1, part2)
}

fn repeating_length(input: &str) -> usize {
    info!(?input, "input string");
    let chars: Vec<char> = input.chars().collect();
    for l in 1..input.len() {
        let mut substr = vec!['?'; l];
        let mut j = 0;
        while j < input.len() {
            if substr[j % l] == '?' {
                substr[j % l] = chars[j];
            }

            if chars[j] != '?' && chars[j] != substr[j % l] {
                debug!(?substr, l, j, chars=?chars[j], substr=?substr[j % l], "break");
                break;
            }
            j += 1;
        }

        if j == input.len() {
            return l;
        }
    }
    return input.len();
}

fn part1(input: &str) -> Result<usize> {
    let answer = input.lines().map(repeating_length).sum();
    Ok(answer)
}

fn part2(input: &str) -> Result<usize> {
    let combined = input.replace("\n", "");
    let answer = repeating_length(&combined);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const EXAMPLE_2: &str = "\
rro??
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

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 16);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE_2)?, 16);
        assert_eq!(part2(EXAMPLE)?, 29);
        Ok(())
    }
}
