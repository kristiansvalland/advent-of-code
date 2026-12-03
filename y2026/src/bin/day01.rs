use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    num::ParseIntError,
};

use anyhow::Result;
fn main() -> Result<()> {
    common::run(2026, 1, part1, part2)
}

fn counts(numbers: &Vec<u64>) -> HashMap<u64, u64> {
    let mut counts = HashMap::new();
    for &n in numbers {
        let entry = counts.entry(n).or_insert(0u64);
        *entry += 1;
    }

    counts
}

fn part1(input: &str) -> Result<u64> {
    const TOP_N: usize = 3;
    let numbers = numbers(input)?;
    let counts = counts(&numbers);

    // Min-heap: pop removes the smallest item
    // lexicografically, meaning the first key has to be count
    let mut heap: BinaryHeap<Reverse<(u64, u64)>> = BinaryHeap::with_capacity(TOP_N + 1);
    for (item, count) in counts {
        heap.push(Reverse((count, item)));
        if heap.len() > TOP_N {
            heap.pop(); // Drops the smallest count
        }
    }

    Ok(heap
        .into_iter()
        .map(|Reverse((_, item))| item)
        .product::<u64>())
}

fn part2(input: &str) -> Result<u64> {
    const BOTTOM_N: usize = 3;
    let numbers = numbers(input)?;
    let counts = counts(&numbers);

    // Max-heap: pop removes the largest item
    let mut heap = BinaryHeap::with_capacity(BOTTOM_N + 1);
    for (item, count) in counts {
        heap.push((count, item));
        if heap.len() > BOTTOM_N {
            heap.pop(); // Drops the smallest count
        }
    }

    Ok(heap.into_iter().map(|(_, item)| item).product::<u64>())
}

fn numbers(input: &str) -> Result<Vec<u64>> {
    let res = input
        .lines()
        .map(|line| u64::from_str_radix(line, 10))
        .collect::<Result<Vec<u64>, ParseIntError>>()?;

    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 186276);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, 193050);
        Ok(())
    }
}
