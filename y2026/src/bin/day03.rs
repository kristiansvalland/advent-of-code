//! Day 3 2026 Advent of code solution

use std::collections::BTreeSet;

use anyhow::{Result, anyhow};
use tracing::debug;
fn main() -> Result<()> {
    common::run(2026, 3, part1, part2)?;

    println!("\n=== Alternative method (slower) ===");
    common::run(2026, 3, part1, part2_alt)
}

fn tree_indices(input: &str) -> Result<(Vec<usize>, usize, usize)> {
    let n_rows = input.lines().count();
    if n_rows == 0 {
        return Ok((Vec::new(), 0, 0));
    }
    let n_cols = input
        .lines()
        .next()
        .expect("verified to have at least one row")
        .chars()
        .count();

    let indices = input
        .lines()
        .enumerate()
        .try_fold(Vec::new(), |mut acc, (line_idx, line)| {
            let n = line.chars().count();
            if n != n_cols {
                return Err(anyhow!(
                    "line {line_idx} has length {n} but must be {n_cols}"
                ));
            }
            let offset = line_idx * n_cols;

            let indices_it = line.chars().enumerate().filter_map(|(i, c)| {
                if c == '#' {
                    return Some(offset + i);
                }
                None
            });

            acc.extend(indices_it);
            Ok(acc)
        })?;

    Ok((indices, n_cols, n_rows))
}

fn count_squares(tree_map: &BTreeSet<usize>, n_cols: usize, n_rows: usize) -> usize {
    let mut count = 0;
    for upper_left in tree_map {
        let i = upper_left / n_cols;
        let j = upper_left % n_cols;

        let max_square_size = (n_cols - j).min(n_rows - i) - 1;
        if max_square_size < 1 {
            continue;
        }

        for square_size in 1..=max_square_size {
            let (tr, bl, br) = (
                upper_left + square_size,
                upper_left + n_cols * square_size,
                upper_left + (n_cols + 1) * square_size,
            );

            if tree_map.contains(&tr) && tree_map.contains(&bl) && tree_map.contains(&br) {
                debug!(square_size, row = i, col = j, "square found");
                count += 1;
            }
        }
    }

    count
}

/// Count number of rotated squared in the forest.
///
/// This is an improved algorithm compared to [`count_rotated_squares`].
///
/// ## Complexity
/// `O(n_trees^2 log(n_trees)`). It loops only the trees, not the grid/square sizes an rotations, meaning
/// The `n_trees^2` factor comes from two for loops, while `log(n_trees)` comes from lookup in `BTreeSet`.
/// Compared to [`count_rotated_squares`], a factor of `n_cols * n_rows` is substituted for `n_trees`, which itself is <= `n_cols * n_rows`.
fn count_rotated_squares_improved(
    mut tree_map: BTreeSet<isize>,
    n_cols: isize,
    n_rows: isize,
) -> usize {
    let mut count = 0;
    while let Some(upper_left) = tree_map.pop_first() {
        let i = upper_left / n_cols;
        let j = upper_left % n_cols;

        // candidate is assumed and later tested to be the clockwise next corner
        // of a potential square
        for candidate in &tree_map {
            let m = candidate / n_cols;
            let n = candidate % n_cols;

            let dm = m - i;
            let dn = n - j;

            // stop early at over- and underflow
            if n <= j || dm > j || i + dm + dn >= n_rows {
                debug!(i, j, m, n, "over/underflow: continue");
                continue;
            }

            let cw2 = candidate + dn * n_cols - dm;
            let cw3 = upper_left + dn * n_cols - dm;

            if tree_map.contains(&cw2) && tree_map.contains(&cw3) {
                debug!(
                    top_left = ?(i, j),
                    ccw1 = ?(m, n),
                    "rotated square found"
                );
                count += 1;
            }
        }
    }

    count
}

/// Count number of rotated squared in the forest.
///
/// ## Complexity
/// `O(n_trees * log(n_trees) * n_cols * n_rows)`
/// Three for loops (`n_trees`, `n_cols` and `n_rows`) and `BTreeSet` lookup.
fn count_rotated_squares(tree_map: &BTreeSet<usize>, n_cols: usize, n_rows: usize) -> usize {
    let mut count = 0;
    for upper_left in tree_map {
        let i = upper_left / n_cols;
        let j = upper_left % n_cols;

        for cwn_row_delta in 0..(n_rows - 1 - i).max(1) {
            // check if CCW-corner underflows
            if cwn_row_delta > j {
                break;
            }

            for hor_size in 1..(n_cols - j) {
                // check if opposite corner (bottom in diamond) overflows
                if hor_size + cwn_row_delta + i >= n_rows {
                    break;
                }

                debug!(upper_left, hor_size, cwn_row_delta, count);

                let cwf = upper_left + hor_size + cwn_row_delta * n_cols;
                let cws =
                    upper_left + (cwn_row_delta + hor_size) * n_cols + hor_size - cwn_row_delta;
                let cwt = upper_left + hor_size * n_cols - cwn_row_delta;

                if tree_map.contains(&cwf) && tree_map.contains(&cws) && tree_map.contains(&cwt) {
                    debug!(
                        top_left = ?(i, j),
                        ccw1 = ?(i + cwn_row_delta, j + hor_size),
                        "rotated square found"
                    );
                    count += 1;
                }
            }
        }
    }

    count
}

fn part1(input: &str) -> Result<usize> {
    let (tree_indices, n_cols, n_rows) = tree_indices(input)?;
    let tree_map = tree_indices.iter().fold(BTreeSet::new(), |mut set, idx| {
        set.insert(*idx);
        set
    });

    Ok(count_squares(&tree_map, n_cols, n_rows))
}

fn part2_alt(input: &str) -> Result<usize> {
    let (tree_indices, n_cols, n_rows) = tree_indices(input)?;
    let tree_map = tree_indices.iter().fold(BTreeSet::new(), |mut set, idx| {
        set.insert(*idx);
        set
    });

    Ok(count_rotated_squares(&tree_map, n_cols, n_rows))
}

fn part2(input: &str) -> Result<usize> {
    let (tree_indices, n_cols, n_rows) = tree_indices(input)?;
    let tree_map = tree_indices.iter().fold(BTreeSet::new(), |mut set, idx| {
        let n = isize::try_from(*idx).unwrap();
        set.insert(n);
        set
    });

    Ok(count_rotated_squares_improved(
        tree_map,
        isize::try_from(n_cols)?,
        isize::try_from(n_rows)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#...#
.....
.....
.....
#...#
";

    const EXAMPLE_2: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_3: &str = "\
#####
#####
#####
#####
#####
";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 1);
        assert_eq!(part1(EXAMPLE_2)?, 1);
        assert_eq!(part1(EXAMPLE_3)?, 30);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, 1);
        assert_eq!(part2(EXAMPLE_2)?, 5);
        assert_eq!(part2(EXAMPLE_3)?, 50);
        Ok(())
    }
}
