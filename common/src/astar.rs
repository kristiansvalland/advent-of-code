//! A* path finding algorithm

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

use anyhow::anyhow;
use ordered_float::NotNan;

pub trait Grapher<K> {
    fn adjecent(&self, node: &K) -> Vec<(K, f32)>;
}

pub trait HeuristicGrapher<K> {
    fn heuristic(&self, from: &K, to: &K) -> f32;
}

pub struct Path;

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct PathComponent<K> {
    /// Cost heuristic
    cost_heuristic: NotNan<f32>,
    /// Actual length traversed
    length: NotNan<f32>,
    at: K,
    previous: Option<K>,
}

pub fn search<K, G>(map: &G, from: &K, to: &K) -> Result<(Vec<K>, f32), anyhow::Error>
where
    G: Grapher<K> + HeuristicGrapher<K>,
    K: Eq + Hash + Clone + Ord,
    // Q: Eq + Hash + ?Sized,
{
    let mut open: BinaryHeap<Reverse<PathComponent<K>>> = BinaryHeap::new();
    let mut seen: HashMap<K, PathComponent<K>> = HashMap::new();
    open.push(Reverse(PathComponent {
        cost_heuristic: NotNan::new(0.0)?,
        length: NotNan::new(0.0)?,
        at: from.clone(),
        previous: None,
    }));

    while let Some(Reverse(current)) = open.pop() {
        if seen.contains_key(&current.at) {
            continue;
        }
        if &current.at == to {
            let cost = current.length;
            let mut ret = vec![current.at.clone()];
            let mut previous = current.previous.as_ref();
            while let Some(parent) = previous {
                let node = seen.get(parent).ok_or(anyhow!("internal error"))?;
                ret.push(node.at.clone());
                previous = node.previous.as_ref();
            }
            ret.reverse();
            return Ok((ret, cost.into()));
        }
        for (neighbour, step_cost) in map.adjecent(&current.at) {
            let step_cost: NotNan<f32> = step_cost.try_into()?;
            open.push(Reverse(PathComponent {
                cost_heuristic: current.length
                    + step_cost
                    + NotNan::new(map.heuristic(&neighbour, to))?,
                length: current.length + step_cost,
                at: neighbour,
                previous: Some(current.at.clone()),
            }));
        }
        seen.insert(current.at.clone(), current);
    }

    Err(anyhow!("no path found"))
}
