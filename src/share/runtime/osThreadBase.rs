/*
 * Port of OpenJDK 25 HotSpot OSThreadBase (share/runtime/osThreadBase.hpp / osThreadBase.cpp)
 *
 * Platform-independent base state for an OS-level thread backing a HotSpot `Thread`.
 */

use std::sync::atomic::{AtomicU8, Ordering};

/// Lifecycle states of an `OSThread` (matches HotSpot `ThreadState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OSThreadState {
    Allocated = 0,
    Initialized = 1,
    Runnable = 2,
    MonitorWait = 3,
    CondvarWait = 4,
    ObjectWait = 5,
    Breakpoint = 6,
    Sleeping = 7,
    Zombie = 8,
}

impl OSThreadState {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Initialized,
            2 => Self::Runnable,
            3 => Self::MonitorWait,
            4 => Self::CondvarWait,
            5 => Self::ObjectWait,
            6 => Self::Breakpoint,
            7 => Self::Sleeping,
            8 => Self::Zombie,
            _ => Self::Allocated,
        }
    }
}

#[derive(Debug)]
pub struct OSThreadBase {
    state: AtomicU8,
}

impl OSThreadBase {
    pub const fn new() -> Self {
        Self {
            state: AtomicU8::new(OSThreadState::Allocated as u8),
        }
    }

    #[inline]
    pub fn get_state(&self) -> OSThreadState {
        OSThreadState::from_u8(self.state.load(Ordering::Acquire))
    }

    #[inline]
    pub fn set_state(&self, state: OSThreadState) {
        self.state.store(state as u8, Ordering::Release);
    }
}

impl Default for OSThreadBase {
    fn default() -> Self {
        Self::new()
    }
}
