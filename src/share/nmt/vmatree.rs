/*
 * Port of OpenJDK 25 HotSpot VMATree (Virtual Memory Area interval tree)
 * (share/nmt/vmatree.hpp / vmatree.cpp)
 */

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VmaState {
    Released,
    Reserved,
    Committed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VmaRegionInfo {
    pub state: VmaState,
    pub mem_tag: u8,
    pub stack_index: usize,
}

/// Port of HotSpot 25 `VMATree` tracking reserved/committed virtual memory intervals.
#[derive(Clone, Debug, Default)]
pub struct VMATree {
    /// Map from region start address -> `(end_address, info)` (disjoint intervals).
    regions: BTreeMap<usize, (usize, VmaRegionInfo)>,
}

impl VMATree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reserve_mapping(&mut self, from: usize, size: usize, mem_tag: u8, stack_index: usize) {
        if size == 0 {
            return;
        }
        self.set_range(
            from,
            from + size,
            VmaRegionInfo {
                state: VmaState::Reserved,
                mem_tag,
                stack_index,
            },
        );
    }

    pub fn commit_mapping(&mut self, from: usize, size: usize, mem_tag: u8, stack_index: usize) {
        if size == 0 {
            return;
        }
        self.set_range(
            from,
            from + size,
            VmaRegionInfo {
                state: VmaState::Committed,
                mem_tag,
                stack_index,
            },
        );
    }

    pub fn release_mapping(&mut self, from: usize, size: usize) {
        if size == 0 {
            return;
        }
        let to = from + size;
        let overlapping: Vec<(usize, usize, VmaRegionInfo)> = self
            .regions
            .iter()
            .filter(|&(&s, &(e, _))| s < to && e > from)
            .map(|(&s, &(e, info))| (s, e, info))
            .collect();
        for (s, e, info) in overlapping {
            self.regions.remove(&s);
            if s < from {
                self.regions.insert(s, (from, info));
            }
            if e > to {
                self.regions.insert(to, (e, info));
            }
        }
    }

    fn set_range(&mut self, from: usize, to: usize, info: VmaRegionInfo) {
        self.release_mapping(from, to - from);
        self.regions.insert(from, (to, info));
    }

    pub fn summary_for_tag(&self, mem_tag: u8) -> (usize, usize) {
        let (mut reserved, mut committed) = (0usize, 0usize);
        for (&s, &(e, info)) in &self.regions {
            if info.mem_tag == mem_tag {
                let len = e - s;
                match info.state {
                    VmaState::Reserved => reserved += len,
                    VmaState::Committed => {
                        reserved += len;
                        committed += len;
                    }
                    VmaState::Released => {}
                }
            }
        }
        (reserved, committed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vmatree_reserve_commit_release_summary() {
        let mut t = VMATree::new();
        t.reserve_mapping(0x10000, 0x4000, 1, 0);
        t.commit_mapping(0x11000, 0x2000, 1, 0);
        assert_eq!(t.summary_for_tag(1), (0x4000, 0x2000));
        t.release_mapping(0x10000, 0x2000);
        assert_eq!(t.summary_for_tag(1), (0x2000, 0x1000));
    }
}
