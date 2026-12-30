/*
 * Port of OpenJDK 25 HotSpot opto/ifg (Interference Graph)
 * (share/opto/ifg.cpp / chaitin.hpp)
 */

use super::indexSet::IndexSet;

/// Live Range Graph / Interference Graph (`PhaseIFG`).
#[derive(Clone, Debug, Default)]
pub struct PhaseIFG {
    adj: Vec<IndexSet>,
}

impl PhaseIFG {
    pub fn new(num_lrg: usize) -> Self {
        Self {
            adj: vec![IndexSet::new(); num_lrg],
        }
    }

    pub fn add_edge(&mut self, a: u32, b: u32) {
        if a == b {
            return;
        }
        let max = a.max(b) as usize;
        if max >= self.adj.len() {
            self.adj.resize(max + 1, IndexSet::new());
        }
        self.adj[a as usize].insert(b);
        self.adj[b as usize].insert(a);
    }

    pub fn interferes(&self, a: u32, b: u32) -> bool {
        self.adj.get(a as usize).is_some_and(|s| s.member(b))
    }

    pub fn degree(&self, lrg: u32) -> usize {
        self.adj.get(lrg as usize).map(|s| s.count()).unwrap_or(0)
    }
}
