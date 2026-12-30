/*
 * Port of OpenJDK 25 HotSpot DumpAllocStats
 * (share/cds/dumpAllocStats.hpp / dumpAllocStats.cpp)
 */

/// Allocation category inside CDS archive (`DumpAllocStats::Type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum AllocStatType {
    Class = 0,
    Symbol = 1,
    ConstantPool = 2,
    Method = 3,
    ConstMethod = 4,
    Other = 5,
    Count = 6,
}

/// Port of HotSpot `DumpAllocStats`.
#[derive(Clone, Debug, Default)]
pub struct DumpAllocStats {
    counts: [usize; AllocStatType::Count as usize],
    bytes: [usize; AllocStatType::Count as usize],
}

impl DumpAllocStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, ty: AllocStatType, size_bytes: usize) {
        let idx = ty as usize;
        self.counts[idx] += 1;
        self.bytes[idx] += size_bytes;
    }

    pub fn total_bytes(&self) -> usize {
        self.bytes.iter().sum()
    }

    pub fn count_of(&self, ty: AllocStatType) -> usize {
        self.counts[ty as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_alloc_stats_accumulates() {
        let mut s = DumpAllocStats::new();
        s.record(AllocStatType::Class, 512);
        s.record(AllocStatType::Symbol, 64);
        assert_eq!(s.total_bytes(), 576);
        assert_eq!(s.count_of(AllocStatType::Class), 1);
    }
}
