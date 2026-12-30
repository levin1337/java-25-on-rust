/*
 * Port of OpenJDK 25 HotSpot BasicLock / BasicObjectLock
 * (share/runtime/basicLock.hpp / basicLock.cpp)
 *
 * In OpenJDK 25 (`LM_LIGHTWEIGHT`), `BasicLock._metadata` acts as an optional
 * per-frame `ObjectMonitor` cache handle (0 when uncached or fast-locked).
 * `BasicObjectLock` pairs a `BasicLock` with the locked object handle (`oop`).
 */

use std::sync::atomic::{AtomicUsize, Ordering};

/// Sentinel metadata value installed during deoptimization (`badDispHeaderDeopt`).
pub const BAD_DISP_HEADER_DEOPT: usize = 0x3;

/// Per-frame lock record matching HotSpot's `BasicLock`.
#[derive(Debug)]
pub struct BasicLock {
    metadata: AtomicUsize,
}

impl Default for BasicLock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for BasicLock {
    fn clone(&self) -> Self {
        Self {
            metadata: AtomicUsize::new(self.get_metadata()),
        }
    }
}

impl BasicLock {
    pub const fn new() -> Self {
        Self {
            metadata: AtomicUsize::new(0),
        }
    }

    #[inline]
    pub fn get_metadata(&self) -> usize {
        self.metadata.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn set_metadata(&self, value: usize) {
        self.metadata.store(value, Ordering::Relaxed);
    }

    /// Marks the lock record with `badDispHeaderDeopt` during deoptimization.
    #[inline]
    pub fn set_bad_metadata_deopt(&self) {
        self.set_metadata(BAD_DISP_HEADER_DEOPT);
    }

    /// Returns the cached `ObjectMonitor` handle (`0` if none) in `LM_LIGHTWEIGHT`.
    #[inline]
    pub fn object_monitor_cache(&self) -> usize {
        self.get_metadata()
    }

    /// Clears the `ObjectMonitor` cache entry.
    #[inline]
    pub fn clear_object_monitor_cache(&self) {
        self.set_metadata(0);
    }

    /// Caches an `ObjectMonitor` handle for fast re-entry/exit.
    #[inline]
    pub fn set_object_monitor_cache(&self, monitor_id: usize) {
        self.set_metadata(monitor_id);
    }

    /// Legacy displaced header accessor.
    #[inline]
    pub fn displaced_header(&self) -> usize {
        self.get_metadata()
    }

    /// Legacy displaced header mutator.
    #[inline]
    pub fn set_displaced_header(&self, header: usize) {
        self.set_metadata(header);
    }

    /// Moves this `BasicLock` state to `dest` (used during frame deoptimization).
    pub fn move_to(&self, dest: &BasicLock) {
        dest.set_metadata(self.get_metadata());
        self.clear_object_monitor_cache();
    }
}

/// Associates a Java object handle (`oop`) with an embedded `BasicLock`.
#[derive(Debug, Default, Clone)]
pub struct BasicObjectLock {
    lock: BasicLock,
    obj: usize,
}

impl BasicObjectLock {
    pub const fn new(obj: usize) -> Self {
        Self {
            lock: BasicLock::new(),
            obj,
        }
    }

    #[inline]
    pub fn obj(&self) -> usize {
        self.obj
    }

    #[inline]
    pub fn set_obj(&mut self, obj: usize) {
        self.obj = obj;
    }

    #[inline]
    pub fn lock(&self) -> &BasicLock {
        &self.lock
    }

    #[inline]
    pub fn lock_mut(&mut self) -> &mut BasicLock {
        &mut self.lock
    }
}
