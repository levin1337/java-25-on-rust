/*
 * Port of OpenJDK 25 HotSpot metaspace statistics structures
 * (share/memory/metaspace/metaspaceStatistics.hpp / metaspaceStatistics.cpp)
 *
 * Defines `InUseChunkStats`, `ArenaStats`, and `ClmsStats` used by
 * `MetaspaceReporter` and `jcmd VM.metaspace`.
 */

use crate::share::memory::metaspace::chunklevel::NUM_CHUNK_LEVELS;

/// Per-level statistics of in-use `Metachunk`s (HotSpot `InUseChunkStats`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InUseChunkStats {
    pub num: usize,
    pub word_size: usize,
    pub committed_words: usize,
    pub used_words: usize,
    pub free_words: usize,
    pub waste_words: usize,
}

impl InUseChunkStats {
    pub const fn new() -> Self {
        Self {
            num: 0,
            word_size: 0,
            committed_words: 0,
            used_words: 0,
            free_words: 0,
            waste_words: 0,
        }
    }

    pub fn add(&mut self, other: &Self) {
        self.num += other.num;
        self.word_size += other.word_size;
        self.committed_words += other.committed_words;
        self.used_words += other.used_words;
        self.free_words += other.free_words;
        self.waste_words += other.waste_words;
    }
}

/// Statistics for a single `MetaspaceArena` (HotSpot `ArenaStats`).
#[derive(Clone, Debug)]
pub struct ArenaStats {
    pub stats: [InUseChunkStats; NUM_CHUNK_LEVELS],
    pub free_blocks_num: usize,
    pub free_blocks_word_size: usize,
}

impl Default for ArenaStats {
    fn default() -> Self {
        Self::new()
    }
}

impl ArenaStats {
    pub const fn new() -> Self {
        Self {
            stats: [InUseChunkStats::new(); NUM_CHUNK_LEVELS],
            free_blocks_num: 0,
            free_blocks_word_size: 0,
        }
    }

    pub fn add(&mut self, other: &Self) {
        for i in 0..NUM_CHUNK_LEVELS {
            self.stats[i].add(&other.stats[i]);
        }
        self.free_blocks_num += other.free_blocks_num;
        self.free_blocks_word_size += other.free_blocks_word_size;
    }

    pub fn totals(&self) -> InUseChunkStats {
        let mut out = InUseChunkStats::new();
        for s in &self.stats {
            out.add(s);
        }
        out
    }
}

/// Combined non-class and class arena statistics for a `ClassLoaderMetaspace`
/// (HotSpot `ClmsStats`).
#[derive(Clone, Debug, Default)]
pub struct ClmsStats {
    pub arena_stats_nonclass: ArenaStats,
    pub arena_stats_class: ArenaStats,
}

impl ClmsStats {
    pub const fn new() -> Self {
        Self {
            arena_stats_nonclass: ArenaStats::new(),
            arena_stats_class: ArenaStats::new(),
        }
    }

    pub fn add(&mut self, other: &Self) {
        self.arena_stats_nonclass.add(&other.arena_stats_nonclass);
        self.arena_stats_class.add(&other.arena_stats_class);
    }

    pub fn totals(&self) -> InUseChunkStats {
        let mut out = self.arena_stats_nonclass.totals();
        out.add(&self.arena_stats_class.totals());
        out
    }
}
