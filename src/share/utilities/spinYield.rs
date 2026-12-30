/*
 * Port of OpenJDK 25 HotSpot SpinYield
 * (share/utilities/spinYield.hpp / spinYield.cpp)
 */

/// Spin-then-yield backoff helper (`SpinYield`).
#[derive(Clone, Debug)]
pub struct SpinYield {
    spin_limit: u32,
    yield_limit: u32,
    spin_count: u32,
    yield_count: u32,
}

impl SpinYield {
    pub const DEFAULT_SPIN_LIMIT: u32 = 4096;
    pub const DEFAULT_YIELD_LIMIT: u32 = 64;

    pub fn new(spin_limit: u32, yield_limit: u32) -> Self {
        Self {
            spin_limit,
            yield_limit,
            spin_count: 0,
            yield_count: 0,
        }
    }

    pub fn wait(&mut self) {
        if self.spin_count < self.spin_limit {
            self.spin_count += 1;
            std::hint::spin_loop();
        } else if self.yield_count < self.yield_limit {
            self.yield_count += 1;
            std::thread::yield_now();
        } else {
            std::thread::sleep(std::time::Duration::from_micros(100));
        }
    }
}

impl Default for SpinYield {
    fn default() -> Self {
        Self::new(Self::DEFAULT_SPIN_LIMIT, Self::DEFAULT_YIELD_LIMIT)
    }
}
