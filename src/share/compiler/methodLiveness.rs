/*
 * Port of OpenJDK 25 HotSpot MethodLiveness
 * (share/compiler/methodLiveness.hpp / methodLiveness.cpp)
 *
 * Backward dataflow bitvector liveness analysis over bytecode basic blocks.
 */

/// Bitvector over local variable slots (`MethodLivenessResult`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodLivenessResult {
    bits: Vec<u64>,
    size: usize,
    is_valid: bool,
}

impl MethodLivenessResult {
    pub fn new(size: usize) -> Self {
        let words = size.div_ceil(64);
        Self {
            bits: vec![0; words],
            size,
            is_valid: true,
        }
    }

    #[inline]
    pub fn is_valid(&self) -> bool {
        self.is_valid
    }

    #[inline]
    pub fn size(&self) -> usize {
        self.size
    }

    #[inline]
    pub fn at_put(&mut self, index: usize, value: bool) {
        if index < self.size {
            let w = index / 64;
            let b = index % 64;
            if value {
                self.bits[w] |= 1u64 << b;
            } else {
                self.bits[w] &= !(1u64 << b);
            }
        }
    }

    #[inline]
    pub fn at(&self, index: usize) -> bool {
        if index < self.size {
            (self.bits[index / 64] & (1u64 << (index % 64))) != 0
        } else {
            false
        }
    }

    /// `self |= other`; returns `true` if `self` changed.
    pub fn set_union(&mut self, other: &Self) -> bool {
        let mut changed = false;
        for (a, &b) in self.bits.iter_mut().zip(other.bits.iter()) {
            let next = *a | b;
            if next != *a {
                *a = next;
                changed = true;
            }
        }
        changed
    }

    /// `self = gen | (exit & !kill)`; returns `true` if `self` changed.
    pub fn merge_transfer(&mut self, gen_set: &Self, kill_set: &Self, exit_set: &Self) -> bool {
        let mut changed = false;
        for i in 0..self.bits.len() {
            let next = gen_set.bits[i] | (exit_set.bits[i] & !kill_set.bits[i]);
            if next != self.bits[i] {
                self.bits[i] = next;
                changed = true;
            }
        }
        changed
    }
}

/// Basic block for `MethodLiveness`.
#[derive(Clone, Debug)]
pub struct LivenessBasicBlock {
    pub start_bci: usize,
    pub limit_bci: usize,
    pub gen_set: MethodLivenessResult,
    pub kill_set: MethodLivenessResult,
    pub entry: MethodLivenessResult,
    pub exit: MethodLivenessResult,
    pub successors: Vec<usize>,
}

/// Port of HotSpot `MethodLiveness`.
#[derive(Clone, Debug)]
pub struct MethodLiveness {
    max_locals: usize,
    blocks: Vec<LivenessBasicBlock>,
}

impl MethodLiveness {
    pub fn new(max_locals: usize) -> Self {
        Self {
            max_locals,
            blocks: Vec::new(),
        }
    }

    pub fn add_block(&mut self, start_bci: usize, limit_bci: usize, successors: Vec<usize>) -> usize {
        let id = self.blocks.len();
        self.blocks.push(LivenessBasicBlock {
            start_bci,
            limit_bci,
            gen_set: MethodLivenessResult::new(self.max_locals),
            kill_set: MethodLivenessResult::new(self.max_locals),
            entry: MethodLivenessResult::new(self.max_locals),
            exit: MethodLivenessResult::new(self.max_locals),
            successors,
        });
        id
    }

    pub fn block_mut(&mut self, id: usize) -> &mut LivenessBasicBlock {
        &mut self.blocks[id]
    }

    /// Standard backward fixed-point dataflow solver (`MethodLiveness::propagate_liveness`).
    pub fn compute_liveness(&mut self) {
        let mut changed = true;
        while changed {
            changed = false;
            for idx in (0..self.blocks.len()).rev() {
                let mut exit = MethodLivenessResult::new(self.max_locals);
                let succs = self.blocks[idx].successors.clone();
                for s in succs {
                    if let Some(sb) = self.blocks.get(s) {
                        exit.set_union(&sb.entry);
                    }
                }
                let blk = &mut self.blocks[idx];
                blk.exit = exit;
                if blk.entry.merge_transfer(&blk.gen_set, &blk.kill_set, &blk.exit) {
                    changed = true;
                }
            }
        }
    }

    pub fn get_liveness_at_block_entry(&self, block_id: usize) -> Option<&MethodLivenessResult> {
        self.blocks.get(block_id).map(|b| &b.entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_liveness_propagates_backwards() {
        let mut ml = MethodLiveness::new(4);
        let b0 = ml.add_block(0, 4, vec![1]);
        let b1 = ml.add_block(4, 8, vec![]);
        // b0 defines local 1; b1 uses local 1 and local 2
        ml.block_mut(b0).kill_set.at_put(1, true);
        ml.block_mut(b1).gen_set.at_put(1, true);
        ml.block_mut(b1).gen_set.at_put(2, true);

        ml.compute_liveness();
        let entry0 = ml.get_liveness_at_block_entry(b0).unwrap();
        assert!(!entry0.at(1)); // killed in b0
        assert!(entry0.at(2));  // live across b0 into b1
    }
}
