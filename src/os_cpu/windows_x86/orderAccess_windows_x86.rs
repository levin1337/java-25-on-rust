//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/orderAccess_windows_x86.hpp`.
//!
//! Memory ordering barriers for x86_64 TSO (Total Store Order):
//! - `loadload`, `storestore`, `loadstore`, `acquire`, `release` are compiler barriers on x86_64.
//! - `storeload` and `fence` emit a full hardware memory barrier (`SeqCst` / `mfence`).
//! - `cross_modify_fence_impl` serializes the instruction pipeline via `cpuid`.

use std::sync::atomic::{Ordering, compiler_fence, fence};

/// Compiler memory barrier (equivalent to MSVC `_ReadWriteBarrier()`).
#[inline]
pub fn compiler_barrier() {
    compiler_fence(Ordering::SeqCst);
}

/// Port of HotSpot `OrderAccess` for Windows x86_64.
pub struct OrderAccess;

impl OrderAccess {
    #[inline]
    pub fn loadload() {
        compiler_barrier();
    }

    #[inline]
    pub fn storestore() {
        compiler_barrier();
    }

    #[inline]
    pub fn loadstore() {
        compiler_barrier();
    }

    #[inline]
    pub fn storeload() {
        Self::fence();
    }

    #[inline]
    pub fn acquire() {
        compiler_fence(Ordering::Acquire);
    }

    #[inline]
    pub fn release() {
        compiler_fence(Ordering::Release);
    }

    /// Full hardware + compiler memory barrier.
    #[inline]
    pub fn fence() {
        fence(Ordering::SeqCst);
        compiler_barrier();
    }

    /// Cross-modifying code fence (`cpuid` serializing instruction on x86_64).
    #[inline]
    pub fn cross_modify_fence_impl() {
        #[cfg(target_arch = "x86_64")]
        {
            #[allow(unused_unsafe)]
            let _ = unsafe { core::arch::x86_64::__cpuid(0) };
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            Self::fence();
        }
    }

    #[inline]
    pub fn cross_modify_fence() {
        Self::cross_modify_fence_impl();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;

    #[test]
    fn test_order_access_barriers() {
        OrderAccess::loadload();
        OrderAccess::storestore();
        OrderAccess::loadstore();
        OrderAccess::acquire();
        OrderAccess::release();
        OrderAccess::storeload();
        OrderAccess::fence();
        OrderAccess::cross_modify_fence();

        // Simple release/acquire handoff across threads
        let data = Arc::new(AtomicUsize::new(0));
        let flag = Arc::new(AtomicUsize::new(0));

        let d2 = Arc::clone(&data);
        let f2 = Arc::clone(&flag);
        let t = thread::spawn(move || {
            d2.store(42, Ordering::Relaxed);
            OrderAccess::release();
            f2.store(1, Ordering::Release);
        });

        while flag.load(Ordering::Acquire) == 0 {
            std::hint::spin_loop();
        }
        OrderAccess::acquire();
        assert_eq!(data.load(Ordering::Relaxed), 42);
        t.join().unwrap();
    }
}
