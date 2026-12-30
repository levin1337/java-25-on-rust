/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrTryLock */
use std::sync::atomic::{AtomicBool, Ordering};
pub struct JfrTryLock<'a> { lock: &'a AtomicBool, acquired: bool }
impl<'a> JfrTryLock<'a> {
    pub fn try_acquire(lock: &'a AtomicBool) -> Self {
        let acquired = !lock.swap(true, Ordering::Acquire);
        Self { lock, acquired }
    }
    pub fn acquired(&self) -> bool { self.acquired }
}
impl<'a> Drop for JfrTryLock<'a> {
    fn drop(&mut self) { if self.acquired { self.lock.store(false, Ordering::Release); } }
}
