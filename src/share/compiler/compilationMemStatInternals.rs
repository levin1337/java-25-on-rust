/*
 * Port of OpenJDK 25 HotSpot CompilationMemStatInternals
 * (share/compiler/compilationMemStatInternals.hpp / compilationMemStatInternals.cpp)
 */

use crate::share::memory::arena::ArenaTag;

/// Per-arena-tag memory usage counter (`ArenaStatCounter`).
#[derive(Clone, Debug, Default)]
pub struct ArenaStatCounter {
    current: usize,
    peak: usize,
    by_tag: [usize; 16],
}

impl ArenaStatCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn account(&mut self, delta: isize, tag: ArenaTag) {
        let idx = (tag as usize) % self.by_tag.len();
        if delta >= 0 {
            let d = delta as usize;
            self.current = self.current.saturating_add(d);
            self.by_tag[idx] = self.by_tag[idx].saturating_add(d);
            if self.current > self.peak {
                self.peak = self.current;
            }
        } else {
            let d = delta.unsigned_abs();
            self.current = self.current.saturating_sub(d);
            self.by_tag[idx] = self.by_tag[idx].saturating_sub(d);
        }
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn peak(&self) -> usize {
        self.peak
    }

    pub fn bytes_for_tag(&self, tag: ArenaTag) -> usize {
        self.by_tag[(tag as usize) % self.by_tag.len()]
    }
}
