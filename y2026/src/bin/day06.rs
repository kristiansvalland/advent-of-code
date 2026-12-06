//! Day 6 2026 Advent of code solution

use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet},
    fmt::Display,
};

use anyhow::Result;
use nom::FindSubstring;
use tracing::{debug, error};

fn bfs(graph: &HashMap<usize, HashSet<usize>>, from: usize) -> HashMap<usize, usize> {
    let mut seen = HashMap::new();
    let mut open = HashSet::new();
    open.insert(from);
    seen.insert(from, 0);
    let mut dist = 0usize;
    while !open.is_empty() {
        dist += 1;
        let frontier = std::mem::take(&mut open);
        for current in frontier {
            let neighbours = graph.get(&current).expect("node missing from graph");
            for neighbour in neighbours {
                if seen.contains_key(neighbour) || *neighbour == from {
                    continue;
                }
                seen.insert(*neighbour, dist);
                open.insert(*neighbour);
            }
        }
    }

    seen
}

fn distance_matrix(graph: &HashMap<usize, HashSet<usize>>) -> BTreeMap<(usize, usize), usize> {
    let mut matrix = BTreeMap::new();

    for &node in graph.keys() {
        let distances = bfs(graph, node);
        for (to, distance) in distances {
            let key = if to > node { (node, to) } else { (to, node) };
            matrix.entry(key).or_insert(distance);
        }
    }

    matrix
}

fn center(graph: &HashMap<usize, HashSet<usize>>) -> usize {
    let distance_matrix = distance_matrix(graph);
    let mut max_distance = HashMap::new();
    for ((left, right), dist) in distance_matrix {
        max_distance
            .entry(left)
            .and_modify(|e| *e = dist.max(*e))
            .or_insert(dist);
        max_distance
            .entry(right)
            .and_modify(|e| *e = dist.max(*e))
            .or_insert(dist);
    }
    let mut heap = BinaryHeap::new();
    for (node, max_dist) in max_distance {
        heap.push(Reverse((max_dist, node)));
    }

    heap.pop().unwrap().0.1
}

fn position_of(
    node_pos: &HashMap<usize, (isize, isize)>,
    points: &[(isize, isize); 3],
    of: usize,
) -> Result<Coordinate> {
    // 1: 47,30
    // 2: 29,59 => delta(-18, 29)
    // 3: 56,35 => delta(9, 5)
    let rdelta2 = (points[1].0 - points[0].0, points[1].1 - points[0].1);
    let rdelta3 = (points[2].0 - points[0].0, points[2].1 - points[0].1);

    let &coord1 = node_pos.get(&1).unwrap();
    let &coord2 = node_pos.get(&2).unwrap();
    let delta2 = (coord2.0 - coord1.0, coord2.1 - coord1.1);
    let coord3 = node_pos.get(&3).unwrap();
    let mut delta3 = (coord3.0 - coord1.0, coord3.1 - coord1.1);
    let coord2026 = node_pos.get(&of).unwrap();
    let mut delta2026 = (coord2026.0 - coord1.0, coord2026.1 - coord1.1);
    let flip = (delta3.0 * delta2.1 - delta3.1 * delta2.0)
        * (rdelta3.0 * rdelta2.1 - rdelta3.1 * rdelta2.0)
        < 0; // cross product aligned?
    if flip {
        debug!("flip!");
        delta3.0 = -delta3.0;
        delta2026.0 = -delta2026.0;
    }

    let mut rotations = 0;
    while !(delta3.0 == rdelta3.0 && delta3.1 == rdelta3.1) {
        if rotations == 3 {
            error!("no rotations helped");
            break;
        }
        rotations += 1;
        delta3 = (-delta3.1, delta3.0);
        delta2026 = (-delta2026.1, delta2026.0);
    }

    debug!(?delta2026, rotations);

    Ok(Coordinate(
        usize::try_from(points[0].0 + delta2026.0)?,
        usize::try_from(points[0].1 + delta2026.1)?,
    ))
}

fn p2(
    graph: &HashMap<usize, HashSet<usize>>,
    positions: &[(isize, isize); 3],
    of: usize,
) -> Result<Coordinate> {
    let corners: BTreeSet<usize> = graph
        .iter()
        .filter(|v| v.1.len() == 2)
        .map(|v| *v.0)
        .collect();
    let upper_left = *corners.first().unwrap();
    let upper_left_dist = bfs(graph, upper_left);
    let mut dists: BinaryHeap<Reverse<(usize, usize)>> = upper_left_dist
        .iter()
        .filter(|v| corners.contains(v.0) && *v.0 != upper_left)
        .map(|v| Reverse((*v.1, *v.0)))
        .collect();
    let (cols, top_right) = dists.pop().unwrap().0;
    let (rows, bottom_left) = dists.pop().unwrap().0;

    let top_right_dist = bfs(graph, top_right);
    let bottom_left_dist = bfs(graph, bottom_left);

    debug!(?upper_left_dist, ?top_right_dist, ?bottom_left_dist);
    let mut node_pos = HashMap::new();
    for node in graph.keys() {
        let m =
            ((upper_left_dist.get(node).unwrap() + top_right_dist.get(node).unwrap()) - cols) / 2;
        let n =
            ((upper_left_dist.get(node).unwrap() + bottom_left_dist.get(node).unwrap()) - rows) / 2;
        node_pos.insert(*node, (isize::try_from(m)?, isize::try_from(n)?));
    }
    debug!(?node_pos);

    position_of(&node_pos, positions, of)
}

fn graph(input: &str) -> Result<HashMap<usize, HashSet<usize>>> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        if line.starts_with('#') {
            // ignore custom line
            continue;
        }
        let dash_n = line.find_substring("-").expect("all lines have dashes");
        let source = str::parse(&line[..dash_n])?;
        line[dash_n + 1..line.len()].split(',').for_each(|n| {
            let to = str::parse(n).expect("valid number");
            graph.entry(source).or_default().insert(to);
            graph.entry(to).or_default().insert(source);
        });
    }

    Ok(graph)
}

fn part1(input: &str) -> Result<usize> {
    let graph = graph(input)?;
    let answer = center(&graph);
    Ok(answer)
}

#[derive(Debug, PartialEq, Eq)]
struct Coordinate(usize, usize);
impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

fn part2(input: &str) -> Result<Coordinate> {
    let numbers = input
        .lines()
        .next()
        .unwrap()
        .strip_prefix("# ")
        .expect("has prefix '# '");
    let numbers = numbers
        .split(' ')
        .map(str::parse::<isize>)
        .collect::<Result<Vec<isize>, _>>()?;
    let positions = [
        (numbers[0], numbers[1]),
        (numbers[2], numbers[3]),
        (numbers[4], numbers[5]),
    ];
    let of = usize::try_from(numbers[6])?;
    let graph = graph(input)?;

    p2(&graph, &positions, of)
}

fn main() -> Result<()> {
    common::run(2026, 6, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
# 11 20 10 22 12 20 7
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 6);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, Coordinate(12, 22));
        Ok(())
    }
}
