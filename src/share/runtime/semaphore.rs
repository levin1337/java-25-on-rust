/*
 * Port of OpenJDK 25 HotSpot Semaphore
 * (share/runtime/semaphore.hpp / semaphore.inline.hpp)
 *
 * Counting semaphore supporting `signal(count)`, `wait()`, `trywait()`,
 * and `wait_timeout(duration)`.
 */

use parking_lot::{Condvar, Mutex};
use std::time::Duration;

pub struct Semaphore {
    count: Mutex<u32>,
    condvar: Condvar,
}

impl Semaphore {
    pub fn new(initial: u32) -> Self {
        Self {
            count: Mutex::new(initial),
            condvar: Condvar::new(),
        }
    }

    /// Increments the semaphore count by `count` and wakes waiting threads.
    pub fn signal(&self, count: u32) {
        if count == 0 {
            return;
        }
        let mut guard = self.count.lock();
        *guard = guard.saturating_add(count);
        if count == 1 {
            self.condvar.notify_one();
        } else {
            self.condvar.notify_all();
        }
    }

    /// Blocks until the semaphore count is > 0, then decrements it.
    pub fn wait(&self) {
        let mut guard = self.count.lock();
        while *guard == 0 {
            self.condvar.wait(&mut guard);
        }
        *guard -= 1;
    }

    /// Non-blocking decrement attempt. Returns `true` if a permit was acquired.
    pub fn trywait(&self) -> bool {
        let mut guard = self.count.lock();
        if *guard > 0 {
            *guard -= 1;
            true
        } else {
            false
        }
    }

    /// Waits up to `timeout` for a permit. Returns `true` if acquired.
    pub fn wait_timeout(&self, timeout: Duration) -> bool {
        let mut guard = self.count.lock();
        if *guard > 0 {
            *guard -= 1;
            return true;
        }
        let res = self.condvar.wait_for(&mut guard, timeout);
        if *guard > 0 {
            *guard -= 1;
            true
        } else {
            !res.timed_out() && false
        }
    }

    pub fn available_permits(&self) -> u32 {
        *self.count.lock()
    }
}

impl Default for Semaphore {
    fn default() -> Self {
        Self::new(0)
    }
}
