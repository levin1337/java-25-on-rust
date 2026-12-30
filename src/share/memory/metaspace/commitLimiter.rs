/*
 * Port of OpenJDK 25 HotSpot metaspace::CommitLimiter
 * (share/memory/metaspace/commitLimiter.hpp / commitLimiter.cpp)
 *
 * Enforces `MaxMetaspaceSize` and GC threshold commit caps for Elastic Metaspace.
 */

use crate::share::memory::metaspace::counters::SizeAtomicCounter;
use std::sync::OnceLock;

/// Limits the number of committed words across a Metaspace context (HotSpot `CommitLimiter`).
#[derive(Debug)]
pub struct CommitLimiter {
    limit: usize,
    committed_words: SizeAtomicCounter,
}

static GLOBAL_LIMITER: OnceLock<CommitLimiter> = OnceLock::new();

impl CommitLimiter {
    /// Creates a limiter with `limit` words (`0` means unlimited / `usize::MAX`).
    pub const fn new(limit: usize) -> Self {
        Self {
            limit: if limit == 0 { usize::MAX } else { limit },
            committed_words: SizeAtomicCounter::new(),
        }
    }

    /// Returns the process-wide global `CommitLimiter`.
    pub fn global() -> &'static Self {
        GLOBAL_LIMITER.get_or_init(|| Self::new(0))
    }

    #[inline]
    pub const fn limit(&self) -> usize {
        self.limit
    }

    #[inline]
    pub fn committed_words(&self) -> usize {
        self.committed_words.get()
    }

    /// Returns how many additional words may still be committed without exceeding the limit.
    #[inline]
    pub fn possible_expansion_words(&self) -> usize {
        self.limit.saturating_sub(self.committed_words.get())
    }

    #[inline]
    pub fn increase_committed(&self, word_size: usize) {
        self.committed_words.increment_by(word_size);
    }

    #[inline]
    pub fn decrease_committed(&self, word_size: usize) {
        self.committed_words.decrement_by(word_size);
    }
}
