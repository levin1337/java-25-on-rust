/*
 * Port of OpenJDK 25 HotSpot JvmtiTrace
 * (share/prims/jvmtiTrace.hpp / jvmtiTrace.cpp)
 */

use std::sync::atomic::{AtomicBool, Ordering};

static TRACE_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Port of HotSpot `JvmtiTrace` (`-XX:TraceJVMTI`).
pub struct JvmtiTrace;

impl JvmtiTrace {
    pub fn initialized() -> bool {
        TRACE_INITIALIZED.load(Ordering::Acquire)
    }

    pub fn initialize() {
        TRACE_INITIALIZED.store(true, Ordering::Release);
    }
}
