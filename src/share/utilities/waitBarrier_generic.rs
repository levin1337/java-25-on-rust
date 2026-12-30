/*
 * Port of OpenJDK 25 HotSpot GenericWaitBarrier
 * (share/utilities/waitBarrier_generic.hpp / waitBarrier_generic.cpp)
 */

use std::sync::{Condvar, Mutex};

/// Cross-platform condition-variable wait barrier (`GenericWaitBarrier`).
pub struct GenericWaitBarrier {
    tag: Mutex<i32>,
    cvar: Condvar,
}

impl Default for GenericWaitBarrier {
    fn default() -> Self {
        Self::new()
    }
}

impl GenericWaitBarrier {
    pub fn new() -> Self {
        Self {
            tag: Mutex::new(0),
            cvar: Condvar::new(),
        }
    }

    pub fn arm(&self, barrier_tag: i32) {
        *self.tag.lock().unwrap() = barrier_tag;
    }

    pub fn disarm(&self) {
        *self.tag.lock().unwrap() = 0;
        self.cvar.notify_all();
    }

    pub fn wait(&self, barrier_tag: i32) {
        let mut guard = self.tag.lock().unwrap();
        while *guard == barrier_tag && barrier_tag != 0 {
            guard = self.cvar.wait(guard).unwrap();
        }
    }
}
