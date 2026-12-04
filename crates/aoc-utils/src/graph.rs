//! Searches over implicit graphs: nodes are any hashable value and edges come
//! from a `neighbors` closure. Grid puzzles, state-space searches and explicit
//! adjacency lists all fit this without building a graph structure first.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fmt::Display;
use std::hash::Hash;

/// Unweighted shortest distance from `start` to every reachable node.
pub fn bfs<N, I>(start: N, mut neighbors: impl FnMut(&N) -> I) -> HashMap<N, usize>
where
    N: Clone + Eq + Hash,
    I: IntoIterator<Item = N>,
{
    let mut dist = HashMap::from([(start.clone(), 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for next in neighbors(&node) {
            if !dist.contains_key(&next) {
                dist.insert(next.clone(), d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

/// Cheapest cost from `start` to every reachable node, with non-negative weights.
pub fn dijkstra<N, I>(start: N, mut neighbors: impl FnMut(&N) -> I) -> HashMap<N, u64>
where
    N: Clone + Eq + Hash + Ord,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut dist = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((cost, node))) = heap.pop() {
        // Stale heap entry: a cheaper route to `node` was already settled.
        if dist.get(&node).is_some_and(|&best| cost > best) {
            continue;
        }
        for (next, w) in neighbors(&node) {
            let c = cost + w;
            if dist.get(&next).is_none_or(|&best| c < best) {
                dist.insert(next.clone(), c);
                heap.push(Reverse((c, next)));
            }
        }
    }
    dist
}

/// Like [`dijkstra`] but stops at the first node satisfying `is_goal`,
/// returning it with its cost.
pub fn dijkstra_to<N, I>(
    start: N,
    mut neighbors: impl FnMut(&N) -> I,
    mut is_goal: impl FnMut(&N) -> bool,
) -> Option<(N, u64)>
where
    N: Clone + Eq + Hash + Ord,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut dist = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((cost, node))) = heap.pop() {
        if is_goal(&node) {
            return Some((node, cost));
        }
        if dist.get(&node).is_some_and(|&best| cost > best) {
            continue;
        }
        for (next, w) in neighbors(&node) {
            let c = cost + w;
            if dist.get(&next).is_none_or(|&best| c < best) {
                dist.insert(next.clone(), c);
                heap.push(Reverse((c, next)));
            }
        }
    }
    None
}

/// Kahn's algorithm. Returns `None` if the graph has a cycle.
///
/// Nodes that only appear as edge targets are included in the output.
pub fn topo_sort<N>(adj: &HashMap<N, Vec<N>>) -> Option<Vec<N>>
where
    N: Clone + Eq + Hash + Ord,
{
    let mut indegree: HashMap<&N, usize> = HashMap::new();
    for (from, tos) in adj {
        indegree.entry(from).or_insert(0);
        for to in tos {
            *indegree.entry(to).or_insert(0) += 1;
        }
    }
    // A min-heap rather than a queue so ties break by `Ord`: the output is
    // deterministic despite HashMap iteration order, and matches puzzles that
    // say "if several steps are ready, pick the alphabetically first".
    let mut ready: BinaryHeap<Reverse<&N>> = indegree
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| Reverse(*n))
        .collect();

    let mut order = Vec::with_capacity(indegree.len());
    while let Some(Reverse(node)) = ready.pop() {
        order.push(node.clone());
        for to in adj.get(node).into_iter().flatten() {
            let d = indegree.get_mut(to).expect("every target was counted");
            *d -= 1;
            if *d == 0 {
                ready.push(Reverse(to));
            }
        }
    }
    (order.len() == indegree.len()).then_some(order)
}

/// Graphviz source for an adjacency list; pipe into `dot -Tsvg` to eyeball a graph.
pub fn to_dot<N: Display>(adj: &HashMap<N, Vec<N>>) -> String {
    let mut out = String::from("digraph {\n");
    for (from, tos) in adj {
        for to in tos {
            out.push_str(&format!("    \"{from}\" -> \"{to}\";\n"));
        }
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Grid, Pos};

    #[test]
    fn bfs_on_grid() {
        let g = Grid::parse("S.#\n..#\n#.E\n");
        let start = g.find(|&c| c == b'S').unwrap();
        let end = g.find(|&c| c == b'E').unwrap();
        let dist = bfs(start, |&p| g.neighbors4(p).filter(|&n| g[n] != b'#'));
        assert_eq!(dist[&end], 4);
        assert!(!dist.contains_key(&Pos::new(2, 0)));
    }

    #[test]
    fn dijkstra_prefers_cheap_detour() {
        let edges: HashMap<char, Vec<(char, u64)>> = HashMap::from([
            ('a', vec![('b', 10), ('c', 1)]),
            ('c', vec![('b', 2)]),
        ]);
        let next = |n: &char| edges.get(n).cloned().unwrap_or_default();
        assert_eq!(dijkstra('a', next)[&'b'], 3);
        assert_eq!(dijkstra_to('a', next, |&n| n == 'b'), Some(('b', 3)));
    }

    #[test]
    fn topo_sort_orders_and_detects_cycles() {
        let dag = HashMap::from([("a", vec!["b", "c"]), ("b", vec!["d"]), ("c", vec!["d"])]);
        assert_eq!(topo_sort(&dag), Some(vec!["a", "b", "c", "d"]));

        let cyclic = HashMap::from([("a", vec!["b"]), ("b", vec!["a"])]);
        assert_eq!(topo_sort(&cyclic), None);
    }
}
