use std::{
    collections::{BTreeSet, HashMap},
    ops::IndexMut,
};

use anyhow::{Result, anyhow};
use tracing::debug;
fn main() -> Result<()> {
    common::run(2026, 9, part1, part2)?;
    Ok(())
}

/// Parse input into a Vec of values and number of cols.
///
/// ## Values
/// - #: 0
/// - -: 1
/// - |: 2
/// - L: 4
/// - F: 8
/// - 7: 16
/// - J: 32
/// - .: 63
fn parse_input(input: &str) -> Result<(Vec<u8>, usize)> {
    let n_rows = input.lines().count();
    if n_rows == 0 {
        return Ok((Vec::new(), 0));
    }
    let n_cols = input.lines().next().unwrap().chars().count();
    let mut ret: Vec<u8> = Vec::with_capacity(n_rows * n_cols);
    let res: Result<(), anyhow::Error> = input.lines().enumerate().try_for_each(|(idx, line)| {
        if let n = line.len()
            && n != n_cols
        {
            return Err(anyhow!("line {} has {} cols, expected {}", idx, n, n_cols));
        }

        line.chars().enumerate().try_for_each(|(cidx, c)| {
            let value = match c {
                '#' => 0,
                '-' => 1,
                '|' => 2,
                'L' => 4,
                'F' => 8,
                '7' => 16,
                'J' => 32,
                '.' => 63, // superposition of the above
                _ => return Err(anyhow!("row {} col {}: unknown char {}", idx, cidx, c)),
            };
            ret.push(value);

            Ok(())
        })
    });
    res?;

    Ok((ret, n_cols))
}

const CONSTRAIN_LEFT: u8 = 63 - 1 - 16 - 32;
const ENFORCE_LEFT: u8 = 1 + 16 + 32;
const CONSTRAIN_RIGHT: u8 = 63 - 1 - 4 - 8;
const ENFORCE_RIGHT: u8 = 1 + 4 + 8;
const CONSTRAIN_UP: u8 = 63 - 2 - 4 - 32;
const ENFORCE_UP: u8 = 2 + 4 + 32;
const CONSTRAIN_DOWN: u8 = 63 - 2 - 8 - 16;
const ENFORCE_DOWN: u8 = 2 + 8 + 16;

fn constrain_neighbours(board: &mut Vec<u8>, idx: usize, n_cols: usize) -> BTreeSet<usize> {
    let mut set = BTreeSet::new();
    let col = idx % n_cols;
    let row = idx / n_cols;
    let value = board[idx];

    // if value is unchanged by constraining left it means the one to the left is constrained right
    if col > 0 {
        let target = board.index_mut(idx - 1);
        let operator = if CONSTRAIN_LEFT & value == value {
            CONSTRAIN_RIGHT
        } else {
            ENFORCE_RIGHT
        };
        if *target & operator != *target {
            *target &= operator;
            if limiting(*target) {
                set.insert(idx - 1);
            }
        }
    }
    if col < n_cols - 1 {
        let target = board.index_mut(idx + 1);
        let operator = if CONSTRAIN_RIGHT & value == value {
            CONSTRAIN_LEFT
        } else {
            ENFORCE_LEFT
        };
        if *target & operator != *target {
            *target &= operator;
            if limiting(*target) {
                set.insert(idx + 1);
            }
        }
    }
    if row > 0 {
        let target = board.index_mut(idx - n_cols);
        let operator = if CONSTRAIN_UP & value == value {
            CONSTRAIN_DOWN
        } else {
            ENFORCE_DOWN
        };
        if *target & operator != *target {
            *target &= operator;
            if limiting(*target) {
                set.insert(idx - n_cols);
            }
        }
    }
    if row < board.len() / n_cols - 1 {
        let target = board.index_mut(idx + n_cols);
        let operator = if CONSTRAIN_DOWN & value == value {
            CONSTRAIN_UP
        } else {
            ENFORCE_UP
        };
        if *target & operator != *target {
            *target &= operator;
            if limiting(*target) {
                set.insert(idx + n_cols);
            }
        }
    }

    set
}

fn constrain_border(mut board: Vec<u8>, n_cols: usize) -> Vec<u8> {
    let n_rows = board.len() / n_cols;
    for cidx in 0..n_cols {
        board[cidx] &= CONSTRAIN_UP; // remove bit for any lead pointing up: |, L, J 
        board[(n_rows - 1) * n_cols + cidx] &= CONSTRAIN_DOWN; // remove |, F, 7
    }
    for ridx in 0..n_rows {
        board[ridx * n_cols] &= CONSTRAIN_LEFT; // remove: -, 7, J
        board[(ridx + 1) * n_cols - 1] &= CONSTRAIN_RIGHT; // remove: -, L, F
    }
    board
}

/// Returns true if the node is any of `[F, J, L, 7, -, |]`, meaning it constrains a neighbour
fn limiting(node: u8) -> bool {
    match node {
        0 | 1 | 2 | 4 | 8 | 16 | 32 => true,
        _ => false,
    }
}

fn constrain_board(mut board: Vec<u8>, n_cols: usize, cycles: bool) -> Vec<u8> {
    let mut open = BTreeSet::new();
    board.iter().enumerate().for_each(|(idx, v)| {
        if limiting(*v) {
            open.insert(idx);
        }
    });

    while let Some(next) = open.pop_first() {
        let mut fixed = constrain_neighbours(&mut board, next, n_cols);
        open.append(&mut fixed);
    }

    if !cycles {
        return board;
    }

    // Number of cells that must be part of the final loop; a cycle may only close once a
    // component spans all of them.
    let n_pipes = board.iter().filter(|v| **v != 0).count();
    let mut open = BTreeSet::new();
    let mut ds = DisjointSet::new();
    (0..board.len()).for_each(|i| ds.add(i));
    board.iter().enumerate().for_each(|(idx, item)| {
        if limiting(*item) {
            connect(&mut ds, idx, *item, n_cols);
        } else {
            open.insert(idx);
        }
    });

    loop {
        let mut merged = false;
        while let Some(node) = open.pop_first() {
            if limiting(board[node]) {
                continue;
            }
            let mut affected_neighbours =
                constrain_self(&mut board, &mut ds, node, n_cols, n_pipes);
            merged |= limiting(board[node]);
            open.append(&mut affected_neighbours);
        }
        // A merge can create new loop-closing sides for cells far away from where it happened,
        // so re-check every undecided cell until a full pass collapses nothing.
        if !merged {
            break;
        }
        open.extend((0..board.len()).filter(|i| !limiting(board[*i])));
    }

    board
}

/// Directions as `(self_enforce, self_constrain, neighbour_enforce)`: the pieces of a cell
/// with an exit that way, the pieces without, and the neighbour's pieces pointing back.
const DIRS: [(u8, u8, u8); 4] = [
    (ENFORCE_LEFT, CONSTRAIN_LEFT, ENFORCE_RIGHT),
    (ENFORCE_RIGHT, CONSTRAIN_RIGHT, ENFORCE_LEFT),
    (ENFORCE_UP, CONSTRAIN_UP, ENFORCE_DOWN),
    (ENFORCE_DOWN, CONSTRAIN_DOWN, ENFORCE_UP),
];

/// Index of the neighbour of `idx` in direction `dir` (index into `DIRS`), if in bounds.
fn neighbour(idx: usize, dir: usize, n_cols: usize, len: usize) -> Option<usize> {
    let col = idx % n_cols;
    match dir {
        0 => (col > 0).then(|| idx - 1),
        1 => (col < n_cols - 1).then(|| idx + 1),
        2 => idx.checked_sub(n_cols),
        _ => Some(idx + n_cols).filter(|n| *n < len),
    }
}

/// Narrows the domain of `idx` from its neighbours' domains, and forbids exits that would
/// close a loop before it spans all `n_pipes` cells. Returns the neighbours to re-check if
/// the domain changed; connects `idx` in `ds` if it collapsed.
fn constrain_self(
    board: &mut [u8],
    ds: &mut DisjointSet,
    idx: usize,
    n_cols: usize,
    n_pipes: usize,
) -> BTreeSet<usize> {
    let mut set = BTreeSet::new();
    let mut mask = 63;
    for (dir, &(self_enforce, self_constrain, neighbour_enforce)) in DIRS.iter().enumerate() {
        let Some(n) = neighbour(idx, dir, n_cols, board.len()) else {
            continue; // border is already constrained
        };
        let nv = board[n];
        if nv & neighbour_enforce == 0 {
            // no option of the neighbour points here
            mask &= self_constrain;
        } else if nv & neighbour_enforce == nv {
            // every option of the neighbour points here
            mask &= self_enforce;
        } else if ds.connected(idx, n) && ds.size(idx) < n_pipes {
            // linking would close a premature loop
            mask &= self_constrain;
        }
        if !limiting(nv) {
            set.insert(n);
        }
    }

    let value = board[idx];
    if value & mask == value {
        return BTreeSet::new();
    }
    board[idx] &= mask;
    if limiting(board[idx]) {
        connect(ds, idx, board[idx], n_cols);
    }
    set
}

/// Unions `idx` with the neighbours its piece `val` has exits towards.
fn connect(ds: &mut DisjointSet, idx: usize, val: u8, n_cols: usize) {
    let len = ds.parents.len();
    for (dir, &(self_enforce, _, _)) in DIRS.iter().enumerate() {
        if val & self_enforce != 0
            && let Some(n) = neighbour(idx, dir, n_cols, len)
        {
            ds.union(idx, n);
        }
    }
}

struct DisjointSet {
    parents: HashMap<usize, usize>,
    size: HashMap<usize, usize>,
}

impl DisjointSet {
    fn new() -> Self {
        Self {
            parents: HashMap::new(),
            size: HashMap::new(),
        }
    }
    fn add(&mut self, item: usize) {
        if self.parents.contains_key(&item) {
            return;
        }
        self.parents.insert(item, item);
        self.size.insert(item, 1);
    }

    fn find(&mut self, item: usize) -> Option<usize> {
        let parent = self.parents.get(&item)?;
        if *parent == item {
            return Some(item);
        }
        let root = self.find(*parent).unwrap();
        *self.parents.get_mut(&item).unwrap() = root;
        Some(root)
    }

    fn union(&mut self, i: usize, j: usize) -> bool {
        let (Some(mut root_i), Some(mut root_j)) = (self.find(i), self.find(j)) else {
            return false; // unknown item
        };

        if root_i == root_j {
            return false; // Already in the same set
        }

        // Attach smaller tree to larger tree
        if self.size[&root_i] > self.size[&root_j] {
            (root_j, root_i) = (root_i, root_j);
        }
        *self.parents.get_mut(&root_i).unwrap() = root_j;
        let size = *self.size.get(&root_i).unwrap();
        *self.size.get_mut(&root_j).unwrap() += size;

        true
    }

    /// Size of the set containing `item`, or 0 if unknown.
    fn size(&mut self, item: usize) -> usize {
        self.find(item).map_or(0, |root| self.size[&root])
    }

    fn connected(&mut self, a: usize, b: usize) -> bool {
        let Some(root_a) = self.find(a) else {
            return false;
        };
        let Some(root_b) = self.find(b) else {
            return false;
        };
        root_a == root_b
    }
}

fn letter(value: u8) -> char {
    match value {
        0 => '#',
        1 => '-',
        2 => '|',
        4 => 'L',
        8 => 'F',
        16 => '7',
        32 => 'J',
        63 => '.',
        _ => '*',
    }
}

fn board_to_string(board: &Vec<u8>, n_cols: usize) -> String {
    let mut s = "".to_owned();
    board.iter().enumerate().for_each(|(idx, node)| {
        if idx > 0 && idx % n_cols == 0 {
            s = format!("{}\n", s);
        }
        s = format!("{}{}", s, letter(*node));
    });
    s
}

fn base_value(value: u8) -> usize {
    match value {
        2 => 2,
        1 => 3,
        4 => 11,
        8 => 5,
        16 => 7,
        32 => 13,
        _ => 0,
    }
}

fn sum_board(board: &Vec<u8>, n_cols: usize) -> usize {
    board.iter().enumerate().fold(0, |agg, (idx, v)| {
        agg + base_value(*v) * (1 + 1000 * (idx % n_cols) + (idx / n_cols))
    })
}

fn part1(input: &str) -> Result<usize> {
    let (board, n_cols) = parse_input(input)?;
    debug!(?board, n_cols, "parsed input");
    let board = constrain_border(board, n_cols);
    debug!(?board, n_cols, "constrained boarder");
    let board = constrain_board(board, n_cols, false);
    debug!(?board, "constrained board");
    println!("{}", board_to_string(&board, n_cols));
    Ok(sum_board(&board, n_cols))
}

fn part2(input: &str) -> Result<usize> {
    let (board, n_cols) = parse_input(input)?;
    debug!(?board, n_cols, "parsed input");
    let board = constrain_border(board, n_cols);
    debug!(?board, n_cols, "constrained boarder");
    let board = constrain_board(board, n_cols, true);
    debug!(?board, "constrained board");
    println!("{}", board_to_string(&board, n_cols));
    Ok(sum_board(&board, n_cols))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?, 290_521);
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?, 662_985);
        Ok(())
    }
}
