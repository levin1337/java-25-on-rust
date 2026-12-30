/*
 * Port of OpenJDK 25 HotSpot OopHandle (share/oops/oopHandle.hpp, oopHandle.inline.hpp)
 *
 * Wraps an atomically-accessed strong oop slot stored in an OopStorage or
 * ClassLoaderData handles area.
 */

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Backing storage slot for an `OopHandle`, storing an encoded oop address atomically.
#[derive(Debug, Default)]
pub struct OopHandleSlot {
    raw_oop: AtomicUsize,
}

impl OopHandleSlot {
    #[inline]
    pub const fn new(raw_oop: usize) -> Self {
        Self {
            raw_oop: AtomicUsize::new(raw_oop),
        }
    }

    #[inline]
    pub fn load(&self) -> usize {
        self.raw_oop.load(Ordering::Acquire)
    }

    #[inline]
    pub fn store(&self, val: usize) {
        self.raw_oop.store(val, Ordering::Release);
    }

    #[inline]
    pub fn swap(&self, new_val: usize) -> usize {
        self.raw_oop.swap(new_val, Ordering::SeqCst)
    }

    #[inline]
    pub fn cmpxchg(&self, old_val: usize, new_val: usize) -> usize {
        match self
            .raw_oop
            .compare_exchange(old_val, new_val, Ordering::SeqCst, Ordering::SeqCst)
        {
            Ok(prev) | Err(prev) => prev,
        }
    }
}

/// Strong handle wrapping an oop slot (`OopHandle` in HotSpot 25).
#[derive(Clone, Debug, Default)]
pub struct OopHandle {
    slot: Option<Arc<OopHandleSlot>>,
}

impl OopHandle {
    /// Constructs an empty `OopHandle`.
    #[inline]
    pub const fn empty() -> Self {
        Self { slot: None }
    }

    /// Constructs an `OopHandle` backed by a newly allocated slot holding `oop_addr`.
    #[inline]
    pub fn new(oop_addr: usize) -> Self {
        Self {
            slot: Some(Arc::new(OopHandleSlot::new(oop_addr))),
        }
    }

    /// Constructs an `OopHandle` from an existing shared slot.
    #[inline]
    pub fn from_slot(slot: Arc<OopHandleSlot>) -> Self {
        Self { slot: Some(slot) }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.slot.is_none()
    }

    /// Resolves the referenced oop (with strong-reference read semantics).
    #[inline]
    pub fn resolve(&self) -> usize {
        self.slot.as_ref().map_or(0, |s| s.load())
    }

    /// Peeks the referenced oop without keeping it alive (`AS_NO_KEEPALIVE`).
    #[inline]
    pub fn peek(&self) -> usize {
        self.slot.as_ref().map_or(0, |s| s.load())
    }

    /// Replaces the oop stored in the handle's slot.
    #[inline]
    pub fn replace(&self, new_oop: usize) {
        if let Some(slot) = &self.slot {
            slot.store(new_oop);
        }
    }

    /// Atomically exchanges the oop in the handle's slot, returning the previous value.
    #[inline]
    pub fn xchg(&self, new_value: usize) -> usize {
        self.slot.as_ref().map_or(0, |s| s.swap(new_value))
    }

    /// Atomically compares and exchanges the oop in the handle's slot.
    #[inline]
    pub fn cmpxchg(&self, old_value: usize, new_value: usize) -> usize {
        self.slot
            .as_ref()
            .map_or(0, |s| s.cmpxchg(old_value, new_value))
    }

    /// Releases the handle, clearing its slot to null and detaching it.
    #[inline]
    pub fn release(&mut self) {
        if let Some(slot) = self.slot.take() {
            slot.store(0);
        }
    }

    /// Swaps two handles in place.
    #[inline]
    pub fn swap(&mut self, other: &mut Self) {
        std::mem::swap(&mut self.slot, &mut other.slot);
    }

    /// Raw pointer to the underlying slot, or null if empty.
    #[inline]
    pub fn ptr_raw(&self) -> *const OopHandleSlot {
        self.slot
            .as_ref()
            .map_or(std::ptr::null(), |s| Arc::as_ptr(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oop_handle_lifecycle() {
        let mut h = OopHandle::new(0x1000);
        assert!(!h.is_empty());
        assert_eq!(h.resolve(), 0x1000);
        assert_eq!(h.peek(), 0x1000);
        assert_eq!(h.cmpxchg(0x1000, 0x2000), 0x1000);
        assert_eq!(h.resolve(), 0x2000);
        assert_eq!(h.xchg(0x3000), 0x2000);
        assert_eq!(h.resolve(), 0x3000);
        h.release();
        assert!(h.is_empty());
        assert_eq!(h.resolve(), 0);
    }
}
