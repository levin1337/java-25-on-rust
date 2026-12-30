/*
 * Port of OpenJDK 25 HotSpot OSThread (share/runtime/osThread.hpp / osThread.cpp)
 *
 * Wraps `OSThreadBase` with OS thread identifier, start routine metadata,
 * and interrupt/priority state.
 */

use super::osThreadBase::{OSThreadBase, OSThreadState};
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};

#[derive(Debug)]
pub struct OSThread {
    base: OSThreadBase,
    thread_id: AtomicU64,
    priority: AtomicI32,
}

impl OSThread {
    pub fn new(os_thread_id: u64) -> Self {
        let base = OSThreadBase::new();
        base.set_state(OSThreadState::Initialized);
        Self {
            base,
            thread_id: AtomicU64::new(os_thread_id),
            priority: AtomicI32::new(5), // NORM_PRIORITY
        }
    }

    #[inline]
    pub fn thread_id(&self) -> u64 {
        self.thread_id.load(Ordering::Acquire)
    }

    #[inline]
    pub fn set_thread_id(&self, id: u64) {
        self.thread_id.store(id, Ordering::Release);
    }

    #[inline]
    pub fn get_state(&self) -> OSThreadState {
        self.base.get_state()
    }

    #[inline]
    pub fn set_state(&self, state: OSThreadState) {
        self.base.set_state(state);
    }

    #[inline]
    pub fn priority(&self) -> i32 {
        self.priority.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn set_priority(&self, prio: i32) {
        self.priority.store(prio, Ordering::Relaxed);
    }
}

impl Default for OSThread {
    fn default() -> Self {
        Self::new(0)
    }
}
