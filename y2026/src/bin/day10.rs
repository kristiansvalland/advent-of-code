use std::collections::HashSet;

use anyhow::{Error, Result, anyhow};
use common::astar::{self, Grapher, HeuristicGrapher, search};
use tracing::debug;
fn main() -> Result<()> {
    common::run(2026, 10, part1, part2)?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    /// Snow crystal, represented as "#"
    Crystal,
    /// Open area, represented as "."
    Open,
    /// Robot, represented as "@"
    Robot,
    /// Shelter, represented as "S"
    Shelter,
}

impl TryFrom<char> for Cell {
    type Error = Error;
    fn try_from(value: char) -> core::result::Result<Self, Self::Error> {
        use Cell::{Crystal, Open, Robot, Shelter};
        Ok(match value {
            '#' => Crystal,
            '.' => Open,
            '@' => Robot,
            'S' => Shelter,
            _ => return Err(anyhow!("unknown cell type: {value}")),
        })
    }
}

fn parse_input(input: &str) -> Result<Vec<Vec<Vec<Cell>>>> {
    let maps = input.trim().split("\n\n").enumerate().try_fold(
        Vec::new(),
        |mut agg, (map_idx, map_instance)| {
            agg.push(map_instance.lines().enumerate().try_fold(
                Vec::new(),
                |mut agg, (line_idx, map_line)| {
                    agg.push(map_line.chars().enumerate().try_fold(
                        Vec::new(),
                        |mut agg, (col, c)| {
                            let cell: Result<Cell, Error> = Cell::try_from(c).map_err(|e| {
                                anyhow!("map {map_idx} row {line_idx} column {col}: {e}")
                            });
                            agg.push(cell?);
                            Ok::<_, Error>(agg)
                        },
                    )?);
                    Ok::<_, Error>(agg)
                },
            )?);
            Ok::<_, Error>(agg)
        },
    )?;
    Ok(maps)
}

const DIRS: [[isize; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

struct Board(Vec<Vec<Cell>>);
impl Board {
    fn open(&self, (m, n): (isize, isize)) -> Option<bool> {
        if m < 0 || n < 0 {
            return None;
        }
        let (m, n) = (m as usize, n as usize);
        let row = self.0.get(m)?;
        let cell = row.get(n)?;

        return Some(match cell {
            Cell::Open | Cell::Shelter | Cell::Robot => true,
            _ => false,
        });
    }
}

impl Grapher<Vec<(isize, isize)>> for Board {
    fn adjecent(&self, node: &Vec<(isize, isize)>) -> Vec<(Vec<(isize, isize)>, f32)> {
        let mut ret = Vec::new();
        for dir in DIRS {
            let mut new_node = node.clone();
            let mut changed = false;
            for (m, n) in new_node.iter_mut() {
                if let Some(true) = self.open((*m + dir[0], *n + dir[1])) {
                    *m += dir[0];
                    *n += dir[1];
                    changed = true;
                }
            }
            if changed {
                ret.push((new_node, 1.0));
            }
        }

        return ret;
    }
}

impl HeuristicGrapher<Vec<(isize, isize)>> for Board {
    fn heuristic(&self, from: &Vec<(isize, isize)>, to: &Vec<(isize, isize)>) -> f32 {
        from.iter().zip(to.iter()).fold(0.0f32, |acc, (from, to)| {
            acc.max(((to.0 - from.0) as f32).abs() + ((to.1 - from.1) as f32).abs())
        })
    }
}

impl Grapher<(usize, usize)> for Board {
    fn adjecent(&self, &(m, n): &(usize, usize)) -> Vec<((usize, usize), f32)> {
        let Some(line) = self.0.get(m) else {
            return Vec::new();
        };
        let mut ret = Vec::new();
        if m > 0 {
            ret.push(((m - 1, n), 1.0f32));
        }
        if m < self.0.len() - 1 {
            ret.push(((m + 1, n), 1.0f32));
        }
        if n > 0 {
            ret.push(((m, n - 1), 1.0f32));
        }
        if n < line.len() - 1 {
            ret.push(((m, n + 1), 1.0f32));
        }
        ret.into_iter()
            .filter(|((m, n), _)| self.0[*m][*n] != Cell::Crystal)
            .collect()
    }
}
impl HeuristicGrapher<(usize, usize)> for Board {
    fn heuristic(&self, (from_m, from_n): &(usize, usize), (to_m, to_n): &(usize, usize)) -> f32 {
        return (to_m.abs_diff(*from_m) as f32).abs() + (to_n.abs_diff(*from_n) as f32).abs();
    }
}

fn steps(boards: Vec<Vec<Vec<Cell>>>) -> Result<usize> {
    let mut answer = 1usize;
    for (bidx, board) in boards.into_iter().enumerate() {
        let mut board_factor = 0usize;
        let mut robots = HashSet::new();
        let mut shelters = HashSet::new();
        for (ridx, row) in board.iter().enumerate() {
            for (cidx, cell) in row.iter().enumerate() {
                if *cell == Cell::Robot {
                    robots.insert((ridx, cidx));
                } else if *cell == Cell::Shelter {
                    shelters.insert((ridx, cidx));
                }
            }
        }

        let board = Board(board);

        'outer: for robot in &robots {
            let shelter_copy = shelters.clone();
            for shelter in shelter_copy {
                let Ok((path, length)) = astar::search(&board, robot, &shelter) else {
                    continue;
                };
                debug!(?robot, ?shelter, ?path, bidx, "found path");
                shelters.remove(&shelter);
                board_factor += length as usize;
                continue 'outer;
            }
            return Err(anyhow!("no path from robot {robot:?}"));
        }
        answer *= board_factor;
    }
    Ok(answer)
}

fn steps_alt(boards: Vec<Vec<Vec<Cell>>>) -> Result<usize> {
    let mut answer = 1usize;
    for (bidx, board) in boards.into_iter().enumerate() {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        for (ridx, row) in board.iter().enumerate() {
            for (cidx, cell) in row.iter().enumerate() {
                if *cell == Cell::Robot {
                    robots.push((ridx as isize, cidx as isize));
                } else if *cell == Cell::Shelter {
                    shelters.push((ridx as isize, cidx as isize));
                }
            }
        }

        let board = Board(board);
        let (_, cost) =
            search(&board, &robots, &shelters).map_err(|e| anyhow!("board {bidx}: {e}"))?;
        answer *= cost.round() as usize;
    }
    Ok(answer)
}

fn part1(input: &str) -> Result<usize> {
    let boards = parse_input(input)?;
    debug!(?boards);
    let steps = steps(boards)?;
    Ok(steps)
}

fn part2(input: &str) -> Result<usize> {
    let boards = parse_input(input)?;
    let steps = steps_alt(boards)?;
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 48384);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, 11424);
        Ok(())
    }
}
