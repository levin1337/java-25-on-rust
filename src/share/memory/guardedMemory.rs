/*
 * Port of OpenJDK 25 HotSpot GuardedMemory (share/memory/guardedMemory.hpp / .cpp)
 *
 * Wraps raw allocations with 16-byte head and tail guard zones filled with
 * `BAD_RESOURCE_VALUE` (0xAB), initializes user memory with `UNINIT_BLOCK_PAD`
 * (0xF1), and poisons freed memory with `FREE_BLOCK_PAD` (0xBA).
 */

use crate::share::memory::allocation::{
    align_up, os_free_aligned, os_malloc_aligned, AllocFailStrategy, MemTag, BAD_RESOURCE_VALUE,
    FREE_BLOCK_PAD, UNINIT_BLOCK_PAD,
};
use std::ptr::NonNull;

/// Number of guard bytes in head and tail guards (HotSpot `Guard::GUARD_SIZE`).
pub const GUARD_SIZE: usize = 16;

/// Guard byte sequence (`0xAB` repeated 16 times).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Guard {
    bytes: [u8; GUARD_SIZE],
}

impl Guard {
    pub fn build(&mut self) {
        self.bytes.fill(BAD_RESOURCE_VALUE);
    }

    pub fn verify(&self) -> bool {
        self.bytes.iter().all(|&b| b == BAD_RESOURCE_VALUE)
    }

    /// # Safety
    /// `ptr` must point to at least `GUARD_SIZE` writable bytes (may be unaligned).
    pub unsafe fn build_unaligned(ptr: *mut u8) {
        unsafe {
            std::ptr::write_bytes(ptr, BAD_RESOURCE_VALUE, GUARD_SIZE);
        }
    }

    /// # Safety
    /// `ptr` must point to at least `GUARD_SIZE` readable bytes (may be unaligned).
    pub unsafe fn verify_unaligned(ptr: *const u8) -> bool {
        for i in 0..GUARD_SIZE {
            let b = unsafe { ptr.add(i).read() };
            if b != BAD_RESOURCE_VALUE {
                return false;
            }
        }
        true
    }
}

/// 16-byte aligned header preceding the user payload (HotSpot `GuardHeader`).
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug)]
pub struct GuardHeader {
    head_guard: Guard,
    user_size: usize,
    tag: usize,
    tag2: usize,
}

impl GuardHeader {
    pub const SIZE: usize = std::mem::size_of::<Self>();
}

/// Stack-allocated wrapper around a guarded memory block.
#[derive(Clone, Copy, Debug)]
pub struct GuardedMemory {
    base_addr: *mut u8,
}

impl GuardedMemory {
    /// Total bytes required to wrap `user_size` bytes with head and tail guards.
    #[inline]
    pub const fn get_total_size(user_size: usize) -> usize {
        GuardHeader::SIZE + user_size + GUARD_SIZE
    }

    /// Size of the head guard header.
    #[inline]
    pub const fn get_head_size() -> usize {
        GuardHeader::SIZE
    }

    /// Size of the tail guard.
    #[inline]
    pub const fn get_tail_size() -> usize {
        GUARD_SIZE
    }

    /// Wraps `base_ptr` (at least `get_total_size(user_size)` bytes, 16-byte aligned)
    /// with head/tail guards and initializes user data with `UNINIT_BLOCK_PAD` (`0xF1`).
    ///
    /// # Safety
    /// `base_ptr` must be non-null, 16-byte aligned, and valid for `get_total_size(user_size)` bytes.
    pub unsafe fn wrap_with_guards(
        base_ptr: *mut u8,
        user_size: usize,
        tag: usize,
        tag2: usize,
    ) -> Self {
        assert!(!base_ptr.is_null(), "Attempt to wrap null with memory guard");
        let gm = Self { base_addr: base_ptr };
        unsafe {
            let hdr = gm.head_header_mut();
            hdr.head_guard.build();
            hdr.user_size = user_size;
            hdr.tag = tag;
            hdr.tag2 = tag2;
            Guard::build_unaligned(gm.tail_guard_ptr());
            gm.set_user_bytes(UNINIT_BLOCK_PAD);
        }
        debug_assert!(unsafe { gm.verify_guards() }, "Expected valid memory guards");
        gm
    }

    /// Reconstructs a `GuardedMemory` handle from an existing user pointer.
    ///
    /// # Safety
    /// `user_ptr` must have been returned by `GuardedMemory::get_user_ptr()`.
    pub unsafe fn from_user_ptr(user_ptr: *mut u8) -> Self {
        assert!(!user_ptr.is_null(), "Invalid null user pointer");
        Self {
            base_addr: unsafe { user_ptr.sub(GuardHeader::SIZE) },
        }
    }

    #[inline]
    unsafe fn head_header(&self) -> &GuardHeader {
        unsafe { &*(self.base_addr as *const GuardHeader) }
    }

    #[inline]
    unsafe fn head_header_mut(&self) -> &mut GuardHeader {
        unsafe { &mut *(self.base_addr as *mut GuardHeader) }
    }

    #[inline]
    unsafe fn tail_guard_ptr(&self) -> *mut u8 {
        unsafe { self.get_user_ptr().add(self.get_user_size()) }
    }

    /// Returns the pointer to the user payload (16-byte aligned).
    #[inline]
    pub unsafe fn get_user_ptr(&self) -> *mut u8 {
        unsafe { self.base_addr.add(GuardHeader::SIZE) }
    }

    /// Returns the user payload size in bytes.
    #[inline]
    pub unsafe fn get_user_size(&self) -> usize {
        unsafe { self.head_header().user_size }
    }

    /// Returns the primary tag word.
    #[inline]
    pub unsafe fn get_tag(&self) -> usize {
        unsafe { self.head_header().tag }
    }

    /// Sets the primary tag word.
    #[inline]
    pub unsafe fn set_tag(&self, tag: usize) {
        unsafe { self.head_header_mut().tag = tag };
    }

    /// Returns the secondary tag word.
    #[inline]
    pub unsafe fn get_tag2(&self) -> usize {
        unsafe { self.head_header().tag2 }
    }

    /// Sets the secondary tag word.
    #[inline]
    pub unsafe fn set_tag2(&self, tag2: usize) {
        unsafe { self.head_header_mut().tag2 = tag2 };
    }

    /// Fills the user data area with `ch`.
    pub unsafe fn set_user_bytes(&self, ch: u8) {
        unsafe {
            let size = self.get_user_size();
            if size > 0 {
                std::ptr::write_bytes(self.get_user_ptr(), ch, size);
            }
        }
    }

    /// Verifies both head and tail guard zones are intact (`0xAB`).
    pub unsafe fn verify_guards(&self) -> bool {
        if self.base_addr.is_null() {
            return false;
        }
        unsafe {
            let head_ok = self.head_header().head_guard.verify();
            if !head_ok {
                return false;
            }
            Guard::verify_unaligned(self.tail_guard_ptr())
        }
    }

    /// Poisons user bytes and guard zones with `FREE_BLOCK_PAD` (`0xBA`) and
    /// returns the original `base_addr` ready to be freed.
    pub unsafe fn release_for_freeing(&mut self) -> *mut u8 {
        let base = self.base_addr;
        unsafe {
            let total = Self::get_total_size(self.get_user_size());
            std::ptr::write_bytes(base, FREE_BLOCK_PAD, total);
        }
        self.base_addr = std::ptr::null_mut();
        base
    }

    /// Allocates a guarded copy of `[ptr, ptr + len)` (HotSpot `GuardedMemory::wrap_copy`).
    ///
    /// # Safety
    /// If `len > 0`, `ptr` must be valid for reading `len` bytes.
    pub unsafe fn wrap_copy(ptr: *const u8, len: usize, tag: usize) -> Option<*mut u8> {
        let total = align_up(Self::get_total_size(len), 16);
        let mem = os_malloc_aligned(total, 16, MemTag::mtInternal, AllocFailStrategy::ReturnNull)?;
        unsafe {
            let gm = Self::wrap_with_guards(mem.as_ptr(), len, tag, total);
            let user = gm.get_user_ptr();
            if len > 0 && !ptr.is_null() {
                std::ptr::copy_nonoverlapping(ptr, user, len);
            }
            Some(user)
        }
    }

    /// Verifies and frees a block allocated by `wrap_copy` (HotSpot `GuardedMemory::free_copy`).
    ///
    /// # Safety
    /// `user_ptr` must have been returned by `wrap_copy`.
    pub unsafe fn free_copy(user_ptr: *mut u8) -> bool {
        if user_ptr.is_null() {
            return true;
        }
        unsafe {
            let mut gm = Self::from_user_ptr(user_ptr);
            let intact = gm.verify_guards();
            let alloc_total = gm.get_tag2();
            let base = gm.release_for_freeing();
            if let Some(nn) = NonNull::new(base) {
                os_free_aligned(nn, alloc_total, 16);
            }
            intact
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarded_memory_detects_overrun_and_underrun() {
        let user_len = 27usize;
        let total = GuardedMemory::get_total_size(user_len);
        let mem = os_malloc_aligned(total, 16, MemTag::mtTest, AllocFailStrategy::ExitOom).unwrap();

        unsafe {
            let mut gm = GuardedMemory::wrap_with_guards(mem.as_ptr(), user_len, 0x1234, 0x5678);
            assert!(gm.verify_guards());
            assert_eq!(gm.get_user_size(), user_len);
            assert_eq!(gm.get_tag(), 0x1234);
            assert_eq!(gm.get_tag2(), 0x5678);

            let user = gm.get_user_ptr();
            assert_eq!((user as usize) % 16, 0);
            for i in 0..user_len {
                assert_eq!(user.add(i).read(), UNINIT_BLOCK_PAD);
            }

            // Reconstruct from user pointer
            let gm2 = GuardedMemory::from_user_ptr(user);
            assert!(gm2.verify_guards());

            // Corrupt tail guard byte -> verify_guards must fail
            user.add(user_len).write(0x00);
            assert!(!gm2.verify_guards());

            // Restore tail guard -> verify_guards passes again
            user.add(user_len).write(BAD_RESOURCE_VALUE);
            assert!(gm2.verify_guards());

            // Corrupt head guard byte -> verify_guards must fail
            mem.as_ptr().write(0x00);
            assert!(!gm2.verify_guards());

            let base = gm.release_for_freeing();
            assert_eq!(base, mem.as_ptr());
            assert_eq!(base.read(), FREE_BLOCK_PAD);
            os_free_aligned(mem, total, 16);
        }
    }

    #[test]
    fn guarded_memory_wrap_and_free_copy() {
        let data = b"HotSpot 25 GuardedMemory";
        unsafe {
            let copy = GuardedMemory::wrap_copy(data.as_ptr(), data.len(), 42).unwrap();
            let slice = std::slice::from_raw_parts(copy, data.len());
            assert_eq!(slice, data);
            assert!(GuardedMemory::free_copy(copy));
        }
    }
}
