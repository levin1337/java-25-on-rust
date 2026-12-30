/*
 * Port of OpenJDK 25 HotSpot WeakHandle (share/oops/weakHandle.hpp, weakHandle.inline.hpp)
 *
 * Wraps an oop stored in weak OopStorage that may be cleared by GC.
 * Callers must check if `resolve()` or `peek()` returns 0 (null).
 */

use super::oopHandle::OopHandleSlot;
use std::fmt;
use std::sync::Arc;

/// Weak handle to a heap object (`WeakHandle` in HotSpot 25).
#[derive(Clone, Debug, Default)]
pub struct WeakHandle {
    slot: Option<Arc<OopHandleSlot>>,
}

impl WeakHandle {
    #[inline]
    pub const fn empty() -> Self {
        Self { slot: None }
    }

    #[inline]
    pub fn new(oop_addr: usize) -> Self {
        Self {
            slot: Some(Arc::new(OopHandleSlot::new(oop_addr))),
        }
    }

    #[inline]
    pub fn from_slot(slot: Arc<OopHandleSlot>) -> Self {
        Self { slot: Some(slot) }
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.slot.is_none()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.slot.is_none()
    }

    /// Resolves the weak oop (`ON_PHANTOM_OOP_REF`), keeping it alive for the GC cycle.
    #[inline]
    pub fn resolve(&self) -> usize {
        self.slot.as_ref().map_or(0, |s| s.load())
    }

    /// Peeks the weak oop without keeping it alive (`ON_PHANTOM_OOP_REF | AS_NO_KEEPALIVE`).
    #[inline]
    pub fn peek(&self) -> usize {
        self.slot.as_ref().map_or(0, |s| s.load())
    }

    /// Replaces the oop stored in the weak slot.
    #[inline]
    pub fn replace(&self, with_obj: usize) {
        if let Some(slot) = &self.slot {
            slot.store(with_obj);
        }
    }

    /// Clears the underlying weak slot (simulating GC weak-reference clearing).
    #[inline]
    pub fn clear(&self) {
        self.replace(0);
    }

    /// Releases the weak handle and clears its slot.
    #[inline]
    pub fn release(&mut self) {
        if let Some(slot) = self.slot.take() {
            slot.store(0);
        }
    }

    #[inline]
    pub fn ptr_raw(&self) -> *const OopHandleSlot {
        self.slot
            .as_ref()
            .map_or(std::ptr::null(), |s| Arc::as_ptr(s))
    }
}

impl fmt::Display for WeakHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WeakHandle(0x{:x})", self.peek())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weak_handle_clear_and_release() {
        let mut wh = WeakHandle::new(0x4000);
        assert!(!wh.is_empty());
        assert_eq!(wh.resolve(), 0x4000);
        wh.clear();
        assert_eq!(wh.peek(), 0);
        wh.replace(0x5000);
        assert_eq!(wh.resolve(), 0x5000);
        wh.release();
        assert!(wh.is_null());
    }
}
