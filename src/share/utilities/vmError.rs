/*
 * Port of OpenJDK 25 HotSpot VMError (`hs_err_pid<pid>.log`)
 * (share/utilities/vmError.hpp / vmError.cpp)
 */

use std::sync::atomic::{AtomicBool, Ordering};

static ERROR_REPORTED: AtomicBool = AtomicBool::new(false);

/// Port of HotSpot `VMError`.
pub struct VMError;

impl VMError {
    pub fn is_error_reported() -> bool {
        ERROR_REPORTED.load(Ordering::Acquire)
    }

    pub fn format_fatal_header(reason: &str, file: &str, line: u32) -> String {
        format!(
            "#\n# A fatal error has been detected by the Java Runtime Environment:\n#\n\
             #  Internal Error ({file}:{line}), pid={}, tid={:?}\n\
             #  {reason}\n#\n",
            std::process::id(),
            std::thread::current().id()
        )
    }

    pub fn mark_error_reported() {
        ERROR_REPORTED.store(true, Ordering::Release);
    }
}
