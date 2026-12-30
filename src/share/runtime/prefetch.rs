/*
 * Port of OpenJDK 25 HotSpot Prefetch (share/runtime/prefetch.hpp)
 *
 * CPU cache prefetch hints for read and write streams.
 */

pub struct Prefetch;

impl Prefetch {
    /// Prefetch memory at `loc + interval` for reading into cache.
    #[inline]
    pub fn read(loc: *const u8, interval: isize) {
        if loc.is_null() {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let addr = loc.wrapping_offset(interval) as *const i8;
            std::arch::x86_64::_mm_prefetch(addr, std::arch::x86_64::_MM_HINT_T0);
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = (loc, interval);
        }
    }

    /// Prefetch memory at `loc + interval` for writing.
    #[inline]
    pub fn write(loc: *mut u8, interval: isize) {
        Self::read(loc as *const u8, interval);
    }
}
