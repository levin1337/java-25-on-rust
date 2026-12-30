/*
 * Port of OpenJDK 25 HotSpot Parker & ParkEvent
 * (share/runtime/park.hpp / park.cpp)
 *
 * Implements:
 *   - `Parker`: JSR-166 per-thread permit-based `park(is_absolute, time)` / `unpark()`.
 *   - `ParkEvent`: Monitor-subsystem per-thread event with `park()`, `park_millis()`, `unpark()`, `reset()`.
 */

use parking_lot::{Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// JSR-166 `LockSupport` backing primitive (`Parker`).
pub struct Parker {
    state: Mutex<i32>, // 0 = no permit, 1 = permit available
    condvar: Condvar,
}

impl Parker {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(0),
            condvar: Condvar::new(),
        }
    }

    /// Parks the current thread.
    /// - If `time == 0`: indefinite wait until `unpark()`.
    /// - If `is_absolute == false`: relative timeout in nanoseconds.
    /// - If `is_absolute == true`: absolute deadline in milliseconds since UNIX epoch.
    pub fn park(&self, is_absolute: bool, time: i64) {
        let mut permit = self.state.lock();
        if *permit > 0 {
            *permit = 0;
            return;
        }
        if time < 0 || (is_absolute && time == 0) {
            return;
        }
        if time == 0 {
            while *permit == 0 {
                self.condvar.wait(&mut permit);
            }
            *permit = 0;
            return;
        }

        let duration = if is_absolute {
            let now_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let remaining_ms = time - now_ms;
            if remaining_ms <= 0 {
                return;
            }
            Duration::from_millis(remaining_ms as u64)
        } else {
            Duration::from_nanos(time as u64)
        };

        let _ = self.condvar.wait_for(&mut permit, duration);
        *permit = 0;
    }

    /// Makes a permit available and wakes a parked thread if any.
    pub fn unpark(&self) {
        let mut permit = self.state.lock();
        let prev = *permit;
        *permit = 1;
        if prev < 1 {
            self.condvar.notify_one();
        }
    }
}

impl Default for Parker {
    fn default() -> Self {
        Self::new()
    }
}

/// Monitor-subsystem `ParkEvent` (type-stable per-thread blocking event).
pub struct ParkEvent {
    associated_thread_id: Mutex<Option<u64>>,
    event: Mutex<i32>, // >0 = signaled, 0 = idle, <0 = parked
    condvar: Condvar,
}

impl ParkEvent {
    pub fn new(thread_id: Option<u64>) -> Self {
        Self {
            associated_thread_id: Mutex::new(thread_id),
            event: Mutex::new(0),
            condvar: Condvar::new(),
        }
    }

    pub fn associated_thread_id(&self) -> Option<u64> {
        *self.associated_thread_id.lock()
    }

    pub fn set_associated_thread_id(&self, thread_id: Option<u64>) {
        *self.associated_thread_id.lock() = thread_id;
    }

    pub fn reset(&self) {
        *self.event.lock() = 0;
    }

    pub fn park(&self) {
        let mut ev = self.event.lock();
        if *ev > 0 {
            *ev = 0;
            return;
        }
        *ev = -1;
        while *ev < 0 {
            self.condvar.wait(&mut ev);
        }
        *ev = 0;
    }

    /// Parks up to `millis` milliseconds. Returns `true` if unparked, `false` on timeout.
    pub fn park_millis(&self, millis: i64) -> bool {
        let mut ev = self.event.lock();
        if *ev > 0 {
            *ev = 0;
            return true;
        }
        if millis <= 0 {
            return false;
        }
        *ev = -1;
        let res = self
            .condvar
            .wait_for(&mut ev, Duration::from_millis(millis as u64));
        let woken = *ev >= 0 && !res.timed_out();
        *ev = 0;
        woken
    }

    pub fn unpark(&self) {
        let mut ev = self.event.lock();
        let prev = *ev;
        *ev = 1;
        if prev < 0 {
            self.condvar.notify_one();
        }
    }
}

impl Default for ParkEvent {
    fn default() -> Self {
        Self::new(None)
    }
}
