/*
 * Port of OpenJDK 25 HotSpot ThreadHeapSampler
 * (share/runtime/threadHeapSampler.hpp / threadHeapSampler.cpp)
 *
 * Implements JEP 331 Low-Overhead Heap Profiling using geometric sampling:
 *   - 48-bit LCG PRNG (`0x5DEECE66D * rnd + 0xB mod 2^48`)
 *   - Inverse exponential CDF (`log2(q) - 26`) * `(-ln(2) * sampling_interval)` + 1
 *   - TLAB + outside-TLAB byte accumulation and threshold tracking
 */

use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};

/// Default sampling interval: 512 KB (matching HotSpot `ThreadHeapSampler::_sampling_interval`).
pub const DEFAULT_SAMPLING_INTERVAL: i32 = 512 * 1024;

static SAMPLING_INTERVAL: AtomicI32 = AtomicI32::new(DEFAULT_SAMPLING_INTERVAL);
static GLOBAL_RND: AtomicU64 = AtomicU64::new(0x1234_5678_9abc);

/// Per-thread geometric heap allocation sampler matching HotSpot 25 `ThreadHeapSampler`.
#[derive(Debug, Clone)]
pub struct ThreadHeapSampler {
    sample_threshold: usize,
    tlab_top_at_sample_start: usize,
    accumulated_tlab_bytes_since_sample: usize,
    accumulated_outside_tlab_bytes_since_sample: usize,
    rnd: u64,
}

impl ThreadHeapSampler {
    const PRNG_MULT: u64 = 0x5DEECE66D;
    const PRNG_ADD: u64 = 0xB;
    const PRNG_MOD_POWER: u32 = 48;
    const PRNG_MOD_MASK: u64 = (1u64 << Self::PRNG_MOD_POWER) - 1;

    pub fn new() -> Self {
        let seed = GLOBAL_RND.fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed) & Self::PRNG_MOD_MASK;
        Self::with_seed(if seed == 0 { 1 } else { seed })
    }

    pub fn with_seed(seed: u64) -> Self {
        let mut sampler = Self {
            sample_threshold: 0,
            tlab_top_at_sample_start: 0,
            accumulated_tlab_bytes_since_sample: 0,
            accumulated_outside_tlab_bytes_since_sample: 0,
            rnd: if seed == 0 { 1 } else { seed & Self::PRNG_MOD_MASK },
        };
        sampler.pick_next_sample();
        sampler
    }

    #[inline]
    pub fn get_sampling_interval() -> i32 {
        SAMPLING_INTERVAL.load(Ordering::Acquire)
    }

    #[inline]
    pub fn set_sampling_interval(sampling_interval: i32) {
        SAMPLING_INTERVAL.store(sampling_interval.max(0), Ordering::Release);
    }

    /// 48-bit LCG matching HotSpot's `ThreadHeapSampler::next_random`.
    #[inline]
    pub fn next_random(rnd: u64) -> u64 {
        (Self::PRNG_MULT.wrapping_mul(rnd).wrapping_add(Self::PRNG_ADD)) & Self::PRNG_MOD_MASK
    }

    /// Computes next geometric sample threshold matching HotSpot's `pick_next_geometric_sample`.
    pub fn pick_next_geometric_sample(&mut self) {
        self.rnd = Self::next_random(self.rnd);
        let q = ((self.rnd >> (Self::PRNG_MOD_POWER - 26)) as u32) as f64 + 1.0;
        let log_val = q.log2() - 26.0;
        let clamped = if log_val > 0.0 { 0.0 } else { log_val };
        let mean = Self::get_sampling_interval() as f64;
        let result = clamped * (-std::f64::consts::LN_2 * mean) + 1.0;
        self.sample_threshold = result.max(1.0) as usize;
    }

    pub fn pick_next_sample(&mut self) {
        if Self::get_sampling_interval() == 0 {
            self.sample_threshold = 0;
            return;
        }
        self.pick_next_geometric_sample();
    }

    #[inline]
    pub fn sample_threshold(&self) -> usize {
        self.sample_threshold
    }

    #[inline]
    pub fn current_tlab_bytes_since_last_sample(&self, tlab_top: usize) -> usize {
        tlab_top.saturating_sub(self.tlab_top_at_sample_start)
    }

    #[inline]
    pub fn tlab_bytes_since_last_sample(&self, tlab_top: usize) -> usize {
        self.accumulated_tlab_bytes_since_sample + self.current_tlab_bytes_since_last_sample(tlab_top)
    }

    #[inline]
    pub fn outside_tlab_bytes_since_last_sample(&self) -> usize {
        self.accumulated_outside_tlab_bytes_since_sample
    }

    #[inline]
    pub fn bytes_since_last_sample(&self, tlab_top: usize) -> usize {
        self.tlab_bytes_since_last_sample(tlab_top) + self.outside_tlab_bytes_since_last_sample()
    }

    #[inline]
    pub fn bytes_until_sample(&self, tlab_top: usize) -> usize {
        let since = self.bytes_since_last_sample(tlab_top);
        self.sample_threshold.saturating_sub(since)
    }

    #[inline]
    pub fn should_sample(&self, tlab_top: usize) -> bool {
        self.bytes_until_sample(tlab_top) == 0
    }

    #[inline]
    pub fn set_tlab_top_at_sample_start(&mut self, tlab_top: usize) {
        self.tlab_top_at_sample_start = tlab_top;
    }

    #[inline]
    pub fn reset_after_sample(&mut self, tlab_top: usize) {
        self.tlab_top_at_sample_start = tlab_top;
        self.accumulated_tlab_bytes_since_sample = 0;
        self.accumulated_outside_tlab_bytes_since_sample = 0;
    }

    #[inline]
    pub fn retire_tlab(&mut self, tlab_top: usize) {
        self.accumulated_tlab_bytes_since_sample += self.current_tlab_bytes_since_last_sample(tlab_top);
        self.tlab_top_at_sample_start = 0;
    }

    #[inline]
    pub fn record_outside_tlab_allocation(&mut self, bytes: usize) {
        self.accumulated_outside_tlab_bytes_since_sample += bytes;
    }

    /// Triggers a sample event, picks the next geometric threshold, and resets counters.
    pub fn sample(&mut self, tlab_top: usize) {
        self.pick_next_sample();
        self.reset_after_sample(tlab_top);
    }
}

impl Default for ThreadHeapSampler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_geometric_sampling_mean_and_tlab_tracking() {
        ThreadHeapSampler::set_sampling_interval(4096);
        let mut sampler = ThreadHeapSampler::with_seed(0x4242);

        let samples = 2000;
        let mut sum: u128 = 0;
        for _ in 0..samples {
            sampler.pick_next_sample();
            let th = sampler.sample_threshold();
            assert!(th >= 1);
            sum += th as u128;
        }
        let mean = (sum as f64) / (samples as f64);
        // Geometric mean around 4096 within generous statistical tolerance
        assert!(mean > 3000.0 && mean < 5500.0, "unexpected sample mean: {mean}");

        // TLAB tracking & threshold trigger
        sampler.reset_after_sample(0x1000);
        let needed = sampler.bytes_until_sample(0x1000);
        assert!(!sampler.should_sample(0x1000));
        assert!(sampler.should_sample(0x1000 + needed));

        // Restore default interval
        ThreadHeapSampler::set_sampling_interval(DEFAULT_SAMPLING_INTERVAL);
    }
}
