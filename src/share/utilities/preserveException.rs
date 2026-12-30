/*
 * Port of OpenJDK 25 HotSpot PreserveExceptionMark
 * (share/utilities/preserveException.hpp / preserveException.cpp)
 */

/// RAII mark preserving a pending Java exception across VM calls (`PreserveExceptionMark`).
pub struct PreserveExceptionMark {
    saved_exception: usize,
}

impl PreserveExceptionMark {
    pub fn new(pending_exception: usize) -> Self {
        Self {
            saved_exception: pending_exception,
        }
    }

    pub fn saved_exception(&self) -> usize {
        self.saved_exception
    }
}
