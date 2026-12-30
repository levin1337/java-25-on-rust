/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrSpinlockHelper */
use std::sync::atomic::{AtomicBool, Ordering};
pub struct JfrSpinlock { locked: AtomicBool }
impl Default for JfrSpinlock { fn default() -> Self { Self { locked: AtomicBool::new(false) } } }
impl JfrSpinlock {
    pub fn lock(&self) { while self.locked.swap(true, Ordering::Acquire) { std::hint::spin_loop(); } }
    pub fn unlock(&self) { self.locked.store(false, Ordering::Release); }
}
