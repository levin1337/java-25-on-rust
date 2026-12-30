/*
 * Port of OpenJDK 25 HotSpot RuntimeService
 * (share/services/runtimeService.hpp / runtimeService.cpp)
 */

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use std::sync::OnceLock;

static VM_INIT_TIME_MS: OnceLock<i64> = OnceLock::new();
static VM_START_INSTANT: OnceLock<Instant> = OnceLock::new();
static SAFEPOINT_COUNT: AtomicI64 = AtomicI64::new(0);
static SAFEPOINT_TIME_NS: AtomicI64 = AtomicI64::new(0);
static SAFEPOINT_SYNC_TIME_NS: AtomicI64 = AtomicI64::new(0);
static APPLICATION_TIME_NS: AtomicI64 = AtomicI64::new(0);

/// Port of HotSpot `RuntimeService`.
pub struct RuntimeService;

impl RuntimeService {
    pub fn init() {
        let _ = VM_START_INSTANT.get_or_init(Instant::now);
        let _ = VM_INIT_TIME_MS.get_or_init(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0)
        });
    }

    pub fn vm_init_done_time() -> i64 {
        Self::init();
        *VM_INIT_TIME_MS.get().unwrap()
    }

    pub fn uptime_ms() -> i64 {
        Self::init();
        VM_START_INSTANT.get().unwrap().elapsed().as_millis() as i64
    }

    pub fn safepoint_count() -> i64 {
        SAFEPOINT_COUNT.load(Ordering::Relaxed)
    }

    pub fn safepoint_time_ms() -> i64 {
        SAFEPOINT_TIME_NS.load(Ordering::Relaxed) / 1_000_000
    }

    pub fn safepoint_sync_time_ms() -> i64 {
        SAFEPOINT_SYNC_TIME_NS.load(Ordering::Relaxed) / 1_000_000
    }

    pub fn application_time_ms() -> i64 {
        APPLICATION_TIME_NS.load(Ordering::Relaxed) / 1_000_000
    }

    pub fn record_safepoint_begin(sync_time_ns: i64) {
        SAFEPOINT_COUNT.fetch_add(1, Ordering::Relaxed);
        SAFEPOINT_SYNC_TIME_NS.fetch_add(sync_time_ns, Ordering::Relaxed);
    }

    pub fn record_safepoint_end(duration_ns: i64) {
        SAFEPOINT_TIME_NS.fetch_add(duration_ns, Ordering::Relaxed);
    }

    pub fn record_application_time(duration_ns: i64) {
        APPLICATION_TIME_NS.fetch_add(duration_ns, Ordering::Relaxed);
    }
}
