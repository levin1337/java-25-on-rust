/*
 * Port of OpenJDK 25 HotSpot MetaspaceStats / MetaspaceCombinedStats
 * (share/memory/metaspaceStats.hpp)
 */

/// Snapshot of reserved, committed, and used bytes for a Metaspace region
/// (HotSpot `MetaspaceStats`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MetaspaceStats {
    reserved: usize,
    committed: usize,
    used: usize,
}

impl MetaspaceStats {
    pub const fn new(reserved: usize, committed: usize, used: usize) -> Self {
        Self {
            reserved,
            committed,
            used,
        }
    }

    #[inline]
    pub const fn reserved(&self) -> usize {
        self.reserved
    }

    #[inline]
    pub const fn committed(&self) -> usize {
        self.committed
    }

    #[inline]
    pub const fn used(&self) -> usize {
        self.used
    }

    pub fn add(&mut self, other: Self) {
        self.reserved += other.reserved;
        self.committed += other.committed;
        self.used += other.used;
    }
}

/// Combined non-class and class-space Metaspace statistics
/// (HotSpot `MetaspaceCombinedStats`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MetaspaceCombinedStats {
    non_class_space_stats: MetaspaceStats,
    class_space_stats: MetaspaceStats,
}

impl MetaspaceCombinedStats {
    pub const fn new(
        non_class_space_stats: MetaspaceStats,
        class_space_stats: MetaspaceStats,
    ) -> Self {
        Self {
            non_class_space_stats,
            class_space_stats,
        }
    }

    #[inline]
    pub const fn non_class_space_stats(&self) -> MetaspaceStats {
        self.non_class_space_stats
    }

    #[inline]
    pub const fn class_space_stats(&self) -> MetaspaceStats {
        self.class_space_stats
    }

    #[inline]
    pub const fn reserved(&self) -> usize {
        self.non_class_space_stats.reserved() + self.class_space_stats.reserved()
    }

    #[inline]
    pub const fn committed(&self) -> usize {
        self.non_class_space_stats.committed() + self.class_space_stats.committed()
    }

    #[inline]
    pub const fn used(&self) -> usize {
        self.non_class_space_stats.used() + self.class_space_stats.used()
    }
}
