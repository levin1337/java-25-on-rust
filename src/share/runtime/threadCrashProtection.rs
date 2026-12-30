/*
 * Port of OpenJDK 25 HotSpot ThreadCrashProtection
 * (share/runtime/threadCrashProtection.hpp)
 *
 * Scoped crash protection wrapper used by JFR/diagnostic code when walking
 * potentially unstable stack frames.
 */

use std::cell::Cell;

thread_local! {
    static CRASH_PROTECTION_ACTIVE: Cell<bool> = const { Cell::new(false) };
}

pub trait CrashProtectionCallback {
    fn call(&mut self);
}

impl<F: FnMut()> CrashProtectionCallback for F {
    fn call(&mut self) {
        self();
    }
}

pub struct ThreadCrashProtection {
    crashed: bool,
}

impl ThreadCrashProtection {
    pub fn new() -> Self {
        Self { crashed: false }
    }

    pub fn is_crash_protected() -> bool {
        CRASH_PROTECTION_ACTIVE.with(|c| c.get())
    }

    /// Executes `callback` under panic/crash protection. Returns `true` if completed normally.
    pub fn call<C: CrashProtectionCallback + std::panic::UnwindSafe>(
        &mut self,
        callback: &mut C,
    ) -> bool {
        CRASH_PROTECTION_ACTIVE.with(|c| c.set(true));
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            callback.call();
        }));
        CRASH_PROTECTION_ACTIVE.with(|c| c.set(false));
        match res {
            Ok(()) => {
                self.crashed = false;
                true
            }
            Err(_) => {
                self.crashed = true;
                false
            }
        }
    }

    pub fn crashed(&self) -> bool {
        self.crashed
    }
}

impl Default for ThreadCrashProtection {
    fn default() -> Self {
        Self::new()
    }
}
