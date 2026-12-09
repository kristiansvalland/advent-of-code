use anyhow::{Result, anyhow};
use tracing::debug;
fn main() -> Result<()> {
    common::run(2026, 8, part1, part2)?;
    Ok(())
}

/// First try at a solution. This obviously does not scale for the large input of part 2.
/// [`password_alt`] is a more performant solution and replaces this one fully, but this is kept for reference only.
fn password(seed: &[u8], start: usize, length: usize) -> String {
    let mut builder: Vec<u8> = Vec::with_capacity(start + length - 1); // 1-indexed?
    builder.extend_from_slice(seed);
    let mut step = 0;
    'outer: while builder.len() < start + length - 1 {
        step += 1;
        for i in 0..step {
            builder.push(*builder.get(2 * step - 2 - i).expect("item"));
            if builder.len() >= start + length - 1 {
                break 'outer;
            }
        }
    }
    return String::from_utf8_lossy(&builder[start - 1..start + length - 1]).to_string();
}

fn letter_at(seed: &[u8], mut l: usize) -> u8 {
    let n = seed.len();
    let mut m = 0;
    while l >= seed.len() && m < 10 {
        m += 1;
        // length after s steps: n + s(s+1)/2
        // => s = floor(-1/2 + sqrt(1+8*(l-n))/2)
        // meaning size_n <= l <= size_{n+1}
        let step = ((-1.0 + f64::sqrt((1 + 8 * (l - seed.len())) as f64)) / 2.0).floor() as usize;
        let previous_step_n = n + (step * (step + 1)) / 2;
        let step_local_idx = l - previous_step_n;
        l = 2 * step - step_local_idx;
    }

    seed[l]
}

fn password_alt(seed: &[u8], start: usize, length: usize) -> String {
    let mut ret = vec![0; length];
    for i in 0..(length) {
        ret[i] = letter_at(seed, start + i - 1)
    }
    return String::from_utf8_lossy(&ret).to_string();
}

fn parse_input(input: &str) -> Result<(&str, usize, usize)> {
    let input = input.trim();
    if let n = input.lines().count()
        && n != 3
    {
        return Err(anyhow!("input must have 3 lines, but has {n}"));
    }
    let mut it = input.lines();
    let seed = it
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .ok_or(anyhow!("line starts with 'Seed: '"))?;
    let start: usize = it
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .ok_or(anyhow!("line starts with 'Password start: '"))?
        .parse()?;
    let length: usize = it
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .ok_or(anyhow!("line starts with 'Password length: '"))?
        .parse()?;

    Ok((seed, start, length))
}

fn part1(input: &str) -> Result<String> {
    let (seed, start, length) = parse_input(input)?;
    debug!(seed, start, length, "parsed input");
    let password = password(seed.as_bytes(), start, length);
    Ok(password)
}

fn part2(input: &str) -> Result<String> {
    let (seed, start, length) = parse_input(input)?;
    let start = start + 100_000_000_000_000;
    debug!(
        seed,
        start, length, "parsed input and added 100_000_000_000_000 to start"
    );
    let password = password_alt(seed.as_bytes(), start, length);
    Ok(password)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, "dceacbed");
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, "edebcaac");
        Ok(())
    }
}
