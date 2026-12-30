/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrVersionSystem */
use std::sync::atomic::{AtomicU64, Ordering};
#[derive(Debug, Default)]
pub struct JfrVersionSystem { tip: AtomicU64 }
impl JfrVersionSystem {
    pub fn new() -> Self { Self { tip: AtomicU64::new(1) } }
    pub fn tip(&self) -> u64 { self.tip.load(Ordering::Acquire) }
    pub fn inc(&self) -> u64 { self.tip.fetch_add(1, Ordering::AcqRel) + 1 }
}
