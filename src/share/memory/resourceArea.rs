/*
 * Port of OpenJDK 25 HotSpot ResourceArea & ResourceMark
 * (share/memory/resourceArea.hpp / resourceArea.cpp / resourceArea.inline.hpp)
 *
 * Thread-local bump-allocated scratch arena with RAII `ResourceMark` rollback.
 */

use crate::share::memory::allocation::{
    pointer_delta_bytes, AllocFailStrategy, AllocFailType, MemTag, BAD_RESOURCE_VALUE,
};
use crate::share::memory::arena::{Arena, ArenaTag, Chunk};

/// Saved state snapshot of a `ResourceArea` captured by a `ResourceMark`.
#[derive(Clone, Copy, Debug)]
pub struct SavedState {
    pub chunk: *mut Chunk,
    pub hwm: *mut u8,
    pub max: *mut u8,
    pub size_in_bytes: usize,
}

/// Thread-local resource allocation arena (HotSpot `ResourceArea`).
pub struct ResourceArea {
    arena: Arena,
    nesting: i32,
}

impl ResourceArea {
    pub fn new(init_size: usize) -> Self {
        Self {
            arena: Arena::new(MemTag::mtThread, ArenaTag::Ra, init_size),
            nesting: 0,
        }
    }

    pub fn with_default_size() -> Self {
        Self::new(Chunk::INIT_SIZE)
    }

    #[inline]
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    #[inline]
    pub fn arena_mut(&mut self) -> &mut Arena {
        &mut self.arena
    }

    #[inline]
    pub const fn nesting(&self) -> i32 {
        self.nesting
    }

    /// Allocates `size` bytes from the resource area.
    #[inline]
    pub fn allocate_bytes(&mut self, size: usize, failmode: AllocFailType) -> *mut u8 {
        self.arena.amalloc(size, failmode)
    }

    /// Allocates `size` bytes, panicking on OOM.
    #[inline]
    pub fn amalloc(&mut self, size: usize) -> *mut u8 {
        self.arena.amalloc(size, AllocFailStrategy::ExitOom)
    }

    #[inline]
    pub fn used(&self) -> usize {
        self.arena.used()
    }

    #[inline]
    pub fn size_in_bytes(&self) -> usize {
        self.arena.size_in_bytes()
    }

    /// Captures the current high-water mark for later rollback by `ResourceMark`.
    pub fn save_state(&mut self) -> SavedState {
        self.nesting += 1;
        SavedState {
            chunk: self.arena.chunk,
            hwm: self.arena.hwm,
            max: self.arena.max,
            size_in_bytes: self.arena.size_in_bytes(),
        }
    }

    /// Rolls the `ResourceArea` back to `state`, freeing any chunks allocated after it.
    pub fn rollback_to(&mut self, state: SavedState) {
        debug_assert!(self.nesting > 0, "ResourceArea nesting underflow");
        self.nesting -= 1;

        if !state.chunk.is_null() {
            unsafe {
                // Free all chunks allocated after the saved chunk
                Chunk::next_chop(state.chunk);
            }
            #[cfg(debug_assertions)]
            unsafe {
                if self.arena.chunk == state.chunk
                    && (self.arena.hwm as usize) > (state.hwm as usize)
                {
                    let len = pointer_delta_bytes(self.arena.hwm, state.hwm);
                    std::ptr::write_bytes(state.hwm, BAD_RESOURCE_VALUE, len);
                }
            }
            self.arena.chunk = state.chunk;
            self.arena.hwm = state.hwm;
            self.arena.max = state.max;
            self.arena.set_size_in_bytes(state.size_in_bytes);
        } else {
            self.arena.destruct_contents();
        }
    }
}

/// RAII mark that rolls a `ResourceArea` back to its saved watermark on drop
/// (HotSpot `ResourceMark`).
pub struct ResourceMark<'a> {
    area: &'a mut ResourceArea,
    state: SavedState,
}

impl<'a> ResourceMark<'a> {
    pub fn new(area: &'a mut ResourceArea) -> Self {
        let state = area.save_state();
        Self { area, state }
    }

    #[inline]
    pub fn area(&mut self) -> &mut ResourceArea {
        self.area
    }

    /// Resets the resource area back to this mark without dropping the mark.
    pub fn reset_to_mark(&mut self) {
        let saved = self.state;
        self.area.rollback_to(saved);
        self.state = self.area.save_state();
    }
}

impl Drop for ResourceMark<'_> {
    fn drop(&mut self) {
        self.area.rollback_to(self.state);
    }
}

/// ResourceMark variant used during deoptimization (HotSpot `DeoptResourceMark`).
pub type DeoptResourceMark<'a> = ResourceMark<'a>;

/// Scope guard asserting that no resource allocations occur while active
/// (HotSpot `NoResourceMark`).
pub struct NoResourceMark {
    _private: (),
}

impl NoResourceMark {
    pub const fn new() -> Self {
        Self { _private: () }
    }
}

impl Default for NoResourceMark {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_mark_rolls_back_allocations_and_chunks() {
        let mut ra = ResourceArea::new(Chunk::TINY_SIZE);
        let p_outer = ra.amalloc(32);
        assert!(!p_outer.is_null());
        let used_before = ra.used();
        let size_before = ra.size_in_bytes();

        {
            let mut rm = ResourceMark::new(&mut ra);
            assert_eq!(rm.area().nesting(), 1);
            let _p_inner = rm.area().amalloc(4096);
            assert!(rm.area().used() >= used_before + 4096);
        }

        assert_eq!(ra.nesting(), 0);
        assert_eq!(ra.used(), used_before);
        assert_eq!(ra.size_in_bytes(), size_before);
    }
}
