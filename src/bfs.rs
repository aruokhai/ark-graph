//! Conventional baseline: integer-indexed adjacency lists + queue-based BFS.

use crate::{Dir, Store};
use std::collections::VecDeque;
use std::mem::size_of;

#[derive(Default)]
pub struct BfsStore {
    parents: Vec<Vec<u32>>,
    children: Vec<Vec<u32>>,
}

/// Visited bitset plus the discovered vertices in discovery order.
pub struct Set {
    bits: Vec<u64>,
    list: Vec<u32>,
}

fn has(bits: &[u64], v: u32) -> bool {
    bits[(v >> 6) as usize] & (1 << (v & 63)) != 0
}

impl BfsStore {
    fn adj(&self, dir: Dir) -> &[Vec<u32>] {
        match dir {
            Dir::Up => &self.parents,
            Dir::Down => &self.children,
        }
    }
}

impl Store for BfsStore {
    type Set = Set;

    fn push(&mut self, parents: &[u32]) {
        let child = self.parents.len() as u32;
        for &p in parents {
            self.children[p as usize].push(child);
        }
        self.parents.push(parents.to_vec());
        self.children.push(Vec::new());
    }

    fn bulk(&mut self, n: u32, edges: &[(u32, u32)]) {
        self.parents = vec![Vec::new(); n as usize];
        self.children = vec![Vec::new(); n as usize];
        for &(p, c) in edges {
            self.parents[c as usize].push(p);
            self.children[p as usize].push(c);
        }
    }

    fn reach(&self, seeds: &[u32], dir: Dir) -> Set {
        let adj = self.adj(dir);
        // ponytail: O(n/64) bitset allocated per query (~125 KB at 1M); stamp-based reuse if it shows up in profiles
        let mut bits = vec![0u64; adj.len().div_ceil(64)];
        let mut list = Vec::new();
        let mut queue: VecDeque<u32> = seeds.iter().copied().collect();
        while let Some(v) = queue.pop_front() {
            for &w in &adj[v as usize] {
                let (word, bit) = ((w >> 6) as usize, 1u64 << (w & 63));
                if bits[word] & bit == 0 {
                    bits[word] |= bit;
                    list.push(w);
                    queue.push_back(w);
                }
            }
        }
        Set { bits, list }
    }

    fn and(&self, a: &Set, b: &Set) -> Set {
        let (small, other) = if a.list.len() <= b.list.len() { (a, b) } else { (b, a) };
        let list = small.list.iter().copied().filter(|&v| has(&other.bits, v)).collect();
        let bits = a.bits.iter().zip(&b.bits).map(|(x, y)| x & y).collect();
        Set { bits, list }
    }

    fn members(&self, s: &Set) -> Vec<u32> {
        s.list.clone()
    }

    fn bytes(&self) -> usize {
        let lists = |v: &Vec<Vec<u32>>| {
            v.capacity() * size_of::<Vec<u32>>() + v.iter().map(|l| l.capacity() * 4).sum::<usize>()
        };
        lists(&self.parents) + lists(&self.children)
    }
}

/// Shape of a traversal, for labelling benchmark rows. Never on the timed path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    /// Number of BFS levels that discovered at least one vertex.
    pub levels: usize,
    pub max_frontier: usize,
    pub size: usize,
}

/// Level-synchronous BFS with the same semantics as [`Store::reach`].
pub fn profile(store: &BfsStore, seeds: &[u32], dir: Dir) -> Profile {
    let adj = store.adj(dir);
    let mut seen = vec![false; adj.len()];
    let mut frontier = seeds.to_vec();
    let (mut levels, mut max_frontier, mut size) = (0, 0, 0);
    loop {
        let mut next = Vec::new();
        for &v in &frontier {
            for &w in &adj[v as usize] {
                if !seen[w as usize] {
                    seen[w as usize] = true;
                    next.push(w);
                }
            }
        }
        if next.is_empty() {
            return Profile { levels, max_frontier, size };
        }
        levels += 1;
        max_frontier = max_frontier.max(next.len());
        size += next.len();
        frontier = next;
    }
}
