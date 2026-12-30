/*
 * Port of OpenJDK 25 HotSpot MemoryUsage
 * (share/services/memoryUsage.hpp)
 */

/// Memory usage snapshot matching HotSpot `MemoryUsage` / `java.lang.management.MemoryUsage`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryUsage {
    init_size: usize,
    used: usize,
    committed: usize,
    max_size: usize,
}

impl MemoryUsage {
    pub const UNDEFINED_SIZE: usize = usize::MAX;

    #[inline]
    pub const fn new(init_size: usize, used: usize, committed: usize, max_size: usize) -> Self {
        Self {
            init_size,
            used,
            committed,
            max_size,
        }
    }

    #[inline]
    pub const fn init_size(&self) -> usize {
        self.init_size
    }

    #[inline]
    pub const fn used(&self) -> usize {
        self.used
    }

    #[inline]
    pub const fn committed(&self) -> usize {
        self.committed
    }

    #[inline]
    pub const fn max_size(&self) -> usize {
        self.max_size
    }

    #[inline]
    pub const fn undefined_size() -> usize {
        Self::UNDEFINED_SIZE
    }

    #[inline]
    pub const fn convert_to_jlong(val: usize) -> i64 {
        if val == Self::UNDEFINED_SIZE {
            -1
        } else if val > i64::MAX as usize {
            i64::MAX
        } else {
            val as i64
        }
    }

    #[inline]
    pub const fn init_size_as_jlong(&self) -> i64 {
        Self::convert_to_jlong(self.init_size)
    }

    #[inline]
    pub const fn used_as_jlong(&self) -> i64 {
        Self::convert_to_jlong(self.used)
    }

    #[inline]
    pub const fn committed_as_jlong(&self) -> i64 {
        Self::convert_to_jlong(self.committed)
    }

    #[inline]
    pub const fn max_size_as_jlong(&self) -> i64 {
        Self::convert_to_jlong(self.max_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_usage_jlong_conversion() {
        let u = MemoryUsage::new(1024, 512, 2048, MemoryUsage::undefined_size());
        assert_eq!(u.init_size_as_jlong(), 1024);
        assert_eq!(u.used_as_jlong(), 512);
        assert_eq!(u.committed_as_jlong(), 2048);
        assert_eq!(u.max_size_as_jlong(), -1);
    }
}
