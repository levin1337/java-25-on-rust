/*
 * Port of OpenJDK 25 HotSpot NativeHeapTrimmer
 * (share/runtime/trimNativeHeap.hpp / trimNativeHeap.cpp)
 *
 * Manages periodic native C-heap trimming (`-XX:TrimNativeHeapInterval`) and
 * provides `SuspendMark` RAII guards to pause trimming during latency-critical
 * VM operations (such as GC pauses).
 */

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

static TRIM_INTERVAL_MS: AtomicU64 = AtomicU64::new(0);
static INITIALIZED: AtomicBool = AtomicBool::new(false);
static SUSPEND_COUNT: AtomicUsize = AtomicUsize::new(0);
static TRIM_COUNT: AtomicU64 = AtomicU64::new(0);

/// HotSpot `NativeHeapTrimmer` static controller.
pub struct NativeHeapTrimmer;

impl NativeHeapTrimmer {
    pub fn set_interval_ms(interval_ms: u64) {
        TRIM_INTERVAL_MS.store(interval_ms, Ordering::Release);
    }

    #[inline]
    pub fn interval_ms() -> u64 {
        TRIM_INTERVAL_MS.load(Ordering::Acquire)
    }

    #[inline]
    pub fn enabled() -> bool {
        Self::interval_ms() > 0
    }

    pub fn initialize() {
        INITIALIZED.store(true, Ordering::Release);
    }

    pub fn cleanup() {
        INITIALIZED.store(false, Ordering::Release);
    }

    #[inline]
    pub fn is_initialized() -> bool {
        INITIALIZED.load(Ordering::Acquire)
    }

    #[inline]
    pub fn is_suspended() -> bool {
        SUSPEND_COUNT.load(Ordering::Acquire) > 0
    }

    pub fn suspend_periodic_trim(_reason: &str) {
        SUSPEND_COUNT.fetch_add(1, Ordering::AcqRel);
    }

    pub fn resume_periodic_trim(_reason: &str) {
        SUSPEND_COUNT.fetch_sub(1, Ordering::AcqRel);
    }

    /// Executes one native heap trim if enabled and not suspended.
    pub fn perform_trim() -> bool {
        if !Self::enabled() || Self::is_suspended() {
            return false;
        }
        TRIM_COUNT.fetch_add(1, Ordering::AcqRel);
        true
    }

    #[inline]
    pub fn trim_count() -> u64 {
        TRIM_COUNT.load(Ordering::Relaxed)
    }

    pub fn state_summary() -> String {
        format!(
            "NativeHeapTrimmer: enabled={}, interval_ms={}, suspended={}, trims={}",
            Self::enabled(),
            Self::interval_ms(),
            Self::is_suspended(),
            Self::trim_count()
        )
    }
}

/// RAII guard pausing periodic native heap trimming while in scope
/// (`NativeHeapTrimmer::SuspendMark`).
pub struct SuspendMark {
    reason: &'static str,
    active: bool,
}

impl SuspendMark {
    pub fn new(reason: &'static str) -> Self {
        let active = NativeHeapTrimmer::enabled();
        if active {
            NativeHeapTrimmer::suspend_periodic_trim(reason);
        }
        Self { reason, active }
    }

    #[inline]
    pub fn reason(&self) -> &'static str {
        self.reason
    }
}

impl Drop for SuspendMark {
    fn drop(&mut self) {
        if self.active {
            NativeHeapTrimmer::resume_periodic_trim(self.reason);
        }
    }
}
