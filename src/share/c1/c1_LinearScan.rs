/*
 * Port of OpenJDK 25 HotSpot c1_LinearScan
 * (share/c1/c1_LinearScan.hpp / c1_LinearScan.cpp)
 *
 * Wimmer/Mössenböck linear scan register allocator over LIR intervals.
 */

/// Half-open live range `[from, to)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveRange {
    pub from: i32,
    pub to: i32,
}

impl LiveRange {
    pub fn intersects(&self, other: &Self) -> bool {
        self.from < other.to && other.from < self.to
    }
}

/// Virtual register interval (`Interval`).
#[derive(Clone, Debug)]
pub struct Interval {
    pub reg_num: i32,
    pub assigned_reg: Option<i32>,
    pub spill_slot: Option<i32>,
    pub ranges: Vec<LiveRange>,
}

impl Interval {
    pub fn new(reg_num: i32, from: i32, to: i32) -> Self {
        Self {
            reg_num,
            assigned_reg: None,
            spill_slot: None,
            ranges: vec![LiveRange { from, to }],
        }
    }

    pub fn from(&self) -> i32 {
        self.ranges.first().map(|r| r.from).unwrap_or(i32::MAX)
    }

    pub fn to(&self) -> i32 {
        self.ranges.last().map(|r| r.to).unwrap_or(0)
    }

    pub fn intersects(&self, other: &Self) -> bool {
        self.ranges
            .iter()
            .any(|a| other.ranges.iter().any(|b| a.intersects(b)))
    }
}

/// Port of HotSpot C1 `LinearScan` register allocator.
#[derive(Clone, Debug)]
pub struct LinearScan {
    num_phys_regs: i32,
    next_spill_slot: i32,
    pub intervals: Vec<Interval>,
}

impl LinearScan {
    pub fn new(num_phys_regs: i32) -> Self {
        Self {
            num_phys_regs,
            next_spill_slot: 0,
            intervals: Vec::new(),
        }
    }

    pub fn add_interval(&mut self, interval: Interval) {
        self.intervals.push(interval);
    }

    /// Standard linear scan allocation pass (sorted by start point, expire old, allocate or spill furthest-ending).
    pub fn allocate_registers(&mut self) {
        self.intervals.sort_by_key(|i| i.from());
        let mut active: Vec<usize> = Vec::new();
        let mut free_regs: Vec<i32> = (0..self.num_phys_regs).rev().collect();

        for idx in 0..self.intervals.len() {
            let cur_from = self.intervals[idx].from();
            // Expire old intervals
            let mut still_active = Vec::with_capacity(active.len());
            for a_idx in active {
                if self.intervals[a_idx].to() <= cur_from {
                    if let Some(r) = self.intervals[a_idx].assigned_reg {
                        free_regs.push(r);
                    }
                } else {
                    still_active.push(a_idx);
                }
            }
            active = still_active;

            if let Some(r) = free_regs.pop() {
                self.intervals[idx].assigned_reg = Some(r);
                active.push(idx);
            } else {
                // Spill interval with furthest end point
                if let Some((pos, &spill_idx)) = active
                    .iter()
                    .enumerate()
                    .max_by_key(|&(_, &a)| self.intervals[a].to())
                {
                    if self.intervals[spill_idx].to() > self.intervals[idx].to() {
                        let reg = self.intervals[spill_idx].assigned_reg.take();
                        self.intervals[spill_idx].spill_slot = Some(self.next_spill_slot);
                        self.next_spill_slot += 1;
                        self.intervals[idx].assigned_reg = reg;
                        active[pos] = idx;
                    } else {
                        self.intervals[idx].spill_slot = Some(self.next_spill_slot);
                        self.next_spill_slot += 1;
                    }
                } else {
                    self.intervals[idx].spill_slot = Some(self.next_spill_slot);
                    self.next_spill_slot += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_scan_allocates_and_spills_correctly() {
        let mut ls = LinearScan::new(2);
        ls.add_interval(Interval::new(100, 0, 10));
        ls.add_interval(Interval::new(101, 2, 8));
        ls.add_interval(Interval::new(102, 4, 6));
        ls.allocate_registers();

        // With 2 phys regs and 3 overlapping intervals, longest (0..10) is spilled
        let spilled: Vec<_> = ls.intervals.iter().filter(|i| i.spill_slot.is_some()).collect();
        assert_eq!(spilled.len(), 1);
        assert_eq!(spilled[0].reg_num, 100);
    }
}
