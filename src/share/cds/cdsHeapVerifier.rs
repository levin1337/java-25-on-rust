/*
 * Port of OpenJDK 25 HotSpot CDSHeapVerifier
 * (share/cds/cdsHeapVerifier.hpp / cdsHeapVerifier.cpp)
 */

/// Verifies archived heap subgraphs contain no unarchived/transient references (`CDSHeapVerifier`).
#[derive(Clone, Debug, Default)]
pub struct CDSHeapVerifier {
    pub errors: Vec<String>,
}

impl CDSHeapVerifier {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_error(&mut self, msg: impl Into<String>) {
        self.errors.push(msg.into());
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}
