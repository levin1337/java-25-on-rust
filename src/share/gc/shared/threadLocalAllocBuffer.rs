/*
 * Port of OpenJDK 25 HotSpot ThreadLocalAllocBuffer (TLAB)
 * (share/gc/shared/threadLocalAllocBuffer.hpp / threadLocalAllocBuffer.cpp)
 */

/// Per-thread bump-pointer allocation buffer (`ThreadLocalAllocBuffer`).
#[derive(Clone, Debug, Default)]
pub struct ThreadLocalAllocBuffer {
    start: usize,
    top: usize,
    pf_top: usize,
    end: usize,
    allocation_end: usize,
    desired_size: usize,
    refill_waste_limit: usize,
    number_of_refills: u32,
    fast_refill_waste: u32,
    slow_refill_waste: u32,
    slow_allocations: u32,
    allocated_before_last_gc: usize,
}

impl ThreadLocalAllocBuffer {
    pub const DEFAULT_MIN_SIZE_WORDS: usize = 256;

    pub fn new(desired_size_words: usize) -> Self {
        Self {
            desired_size: desired_size_words.max(Self::DEFAULT_MIN_SIZE_WORDS),
            refill_waste_limit: (desired_size_words / 64).max(16),
            ..Self::default()
        }
    }

    pub fn fill(&mut self, start: usize, top: usize, size_bytes: usize) {
        self.start = start;
        self.top = top;
        self.pf_top = top;
        self.end = start + size_bytes;
        self.allocation_end = self.end;
        self.number_of_refills += 1;
    }

    #[inline]
    pub fn allocate(&mut self, size_bytes: usize) -> Option<usize> {
        let next = self.top.checked_add(size_bytes)?;
        if next <= self.end {
            let obj = self.top;
            self.top = next;
            Some(obj)
        } else {
            None
        }
    }

    pub fn free(&self) -> usize {
        self.end.saturating_sub(self.top)
    }

    pub fn used_bytes(&self) -> usize {
        self.top.saturating_sub(self.start)
    }

    pub fn retire(&mut self) -> usize {
        let waste = self.free();
        self.start = 0;
        self.top = 0;
        self.pf_top = 0;
        self.end = 0;
        self.allocation_end = 0;
        waste
    }

    pub fn desired_size(&self) -> usize {
        self.desired_size
    }

    pub fn refill_waste_limit(&self) -> usize {
        self.refill_waste_limit
    }

    pub fn number_of_refills(&self) -> u32 {
        self.number_of_refills
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlab_bump_alloc_and_retire() {
        let mut tlab = ThreadLocalAllocBuffer::new(1024);
        tlab.fill(0x1000, 0x1000, 256);
        assert_eq!(tlab.allocate(64), Some(0x1000));
        assert_eq!(tlab.allocate(64), Some(0x1040));
        assert_eq!(tlab.used_bytes(), 128);
        assert_eq!(tlab.allocate(200), None);
        assert_eq!(tlab.retire(), 128);
    }
}
