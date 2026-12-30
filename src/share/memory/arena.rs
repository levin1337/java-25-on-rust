/*
 * Port of OpenJDK 25 HotSpot Arena & Chunk (share/memory/arena.hpp / arena.cpp)
 *
 * Fast bump-pointer arena allocator backed by a singly-linked list of raw
 * `Chunk`s, supporting `Amalloc`, `AmallocWords`, fast LIFO `Afree`,
 * `Arealloc`, `contains`, `used`, and `ArenaTag` NMT/compiler accounting.
 */

use crate::share::memory::allocation::{
    align_up, is_aligned, os_free_aligned, os_malloc_aligned, pointer_delta_bytes,
    AllocFailStrategy, AllocFailType, MemTag, BAD_RESOURCE_VALUE, BYTES_PER_LONG, BYTES_PER_WORD,
    K,
};
use parking_lot::Mutex;
use std::ptr::NonNull;

/// Alignment used by `Arena::amalloc` (HotSpot `ARENA_AMALLOC_ALIGNMENT`).
pub const ARENA_AMALLOC_ALIGNMENT: usize = BYTES_PER_LONG;

/// Align `x` up to `ARENA_AMALLOC_ALIGNMENT`.
#[inline]
pub const fn arena_align(x: usize) -> usize {
    align_up(x, ARENA_AMALLOC_ALIGNMENT)
}

/// Guard holding the global chunk pool lock (HotSpot `ChunkPoolLocker`).
static CHUNK_POOL_LOCK: Mutex<()> = Mutex::new(());

pub struct ChunkPoolLocker<'a> {
    _guard: parking_lot::MutexGuard<'a, ()>,
}

impl ChunkPoolLocker<'static> {
    pub fn lock() -> Self {
        Self {
            _guard: CHUNK_POOL_LOCK.lock(),
        }
    }
}

/// Raw memory chunk header in a singly-linked list (HotSpot `Chunk`).
/// Payload bytes immediately follow `Chunk` at `aligned_overhead_size()`.
#[repr(C)]
pub struct Chunk {
    next: *mut Chunk,
    len: usize,
    stamp: u64,
}

impl Chunk {
    #[cfg(target_pointer_width = "64")]
    pub const SLACK: usize = 40;
    #[cfg(not(target_pointer_width = "64"))]
    pub const SLACK: usize = 24;

    pub const TINY_SIZE: usize = 256 - Self::SLACK;
    pub const INIT_SIZE: usize = 1 * K - Self::SLACK;
    pub const MEDIUM_SIZE: usize = 10 * K - Self::SLACK;
    pub const DEFAULT_SIZE: usize = 32 * K - Self::SLACK;
    pub const MAX_DEFAULT_SIZE: usize = Self::DEFAULT_SIZE;

    #[inline]
    pub const fn aligned_overhead_size() -> usize {
        arena_align(std::mem::size_of::<Chunk>())
    }

    #[inline]
    pub const fn total_alloc_size(payload_len: usize) -> usize {
        Self::aligned_overhead_size() + arena_align(payload_len)
    }

    /// Allocates a new `Chunk` with at least `length` payload bytes.
    pub fn alloc(length: usize, mem_tag: MemTag, failmode: AllocFailType) -> *mut Chunk {
        let aligned_len = arena_align(length);
        let total = Self::aligned_overhead_size() + aligned_len;
        let Some(nn) = os_malloc_aligned(total, ARENA_AMALLOC_ALIGNMENT, mem_tag, failmode) else {
            return std::ptr::null_mut();
        };
        let chunk = nn.as_ptr() as *mut Chunk;
        unsafe {
            chunk.write(Chunk {
                next: std::ptr::null_mut(),
                len: aligned_len,
                stamp: 0,
            });
        }
        chunk
    }

    /// Frees `chunk` and all chunks following it in the linked list (`Chunk::chop`).
    ///
    /// # Safety
    /// `chunk` and every reachable `next` pointer must have been allocated by `Chunk::alloc`.
    pub unsafe fn chop(mut chunk: *mut Chunk) {
        while !chunk.is_null() {
            unsafe {
                let next = (*chunk).next;
                let total = Self::aligned_overhead_size() + (*chunk).len;
                if let Some(nn) = NonNull::new(chunk as *mut u8) {
                    os_free_aligned(nn, total, ARENA_AMALLOC_ALIGNMENT);
                }
                chunk = next;
            }
        }
    }

    /// Frees all chunks strictly after `chunk` and sets `chunk.next = null` (`Chunk::next_chop`).
    ///
    /// # Safety
    /// `chunk` must be a valid pointer allocated by `Chunk::alloc`.
    pub unsafe fn next_chop(chunk: *mut Chunk) {
        if !chunk.is_null() {
            unsafe {
                let next = (*chunk).next;
                (*chunk).next = std::ptr::null_mut();
                Self::chop(next);
            }
        }
    }

    #[inline]
    pub const fn length(&self) -> usize {
        self.len
    }

    #[inline]
    pub const fn next(&self) -> *mut Chunk {
        self.next
    }

    #[inline]
    pub fn set_next(&mut self, n: *mut Chunk) {
        self.next = n;
    }

    #[inline]
    pub fn bottom(&self) -> *mut u8 {
        (self as *const Chunk as *mut u8).wrapping_add(Self::aligned_overhead_size())
    }

    #[inline]
    pub fn top(&self) -> *mut u8 {
        self.bottom().wrapping_add(self.len)
    }

    #[inline]
    pub fn contains(&self, p: *const u8) -> bool {
        let addr = p as usize;
        addr >= (self.bottom() as usize) && addr <= (self.top() as usize)
    }

    #[inline]
    pub const fn stamp(&self) -> u64 {
        self.stamp
    }

    #[inline]
    pub fn set_stamp(&mut self, v: u64) {
        self.stamp = v;
    }
}

/// Arena classification tags (HotSpot `Arena::Tag`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ArenaTag {
    Ra = 0,
    Node = 1,
    Comp = 2,
    Type = 3,
    States = 4,
    RegLive = 5,
    RegSplit = 6,
    SuperWord = 7,
    CiEnv = 8,
    Ha = 9,
    #[default]
    Other = 10,
}

impl ArenaTag {
    pub const COUNT: usize = 11;

    pub const fn name(self) -> &'static str {
        match self {
            Self::Ra => "ra",
            Self::Node => "node",
            Self::Comp => "comp",
            Self::Type => "type",
            Self::States => "states",
            Self::RegLive => "reglive",
            Self::RegSplit => "regsplit",
            Self::SuperWord => "superword",
            Self::CiEnv => "cienv",
            Self::Ha => "ha",
            Self::Other => "other",
        }
    }

    pub const fn desc(self) -> &'static str {
        match self {
            Self::Ra => "Resource areas",
            Self::Node => "C2 Node arena",
            Self::Comp => "C2 Compile arena",
            Self::Type => "C2 Type arena",
            Self::States => "C2 Matcher States Arena",
            Self::RegLive => "C2 Register Allocation Live Arenas",
            Self::RegSplit => "C2 Register Allocation Split Arena",
            Self::SuperWord => "C2 SuperWord Arenas",
            Self::CiEnv => "CI Env Arena",
            Self::Ha => "Handle area",
            Self::Other => "Other arenas",
        }
    }
}

/// Fast bump-pointer memory arena (HotSpot `Arena`).
pub struct Arena {
    mem_tag: MemTag,
    tag: ArenaTag,
    size_in_bytes: usize,
    pub(crate) first: *mut Chunk,
    pub(crate) chunk: *mut Chunk,
    pub(crate) hwm: *mut u8,
    pub(crate) max: *mut u8,
}

unsafe impl Send for Arena {}

impl Arena {
    /// Creates a new `Arena` with an initial chunk of `init_size` bytes.
    pub fn new(mem_tag: MemTag, tag: ArenaTag, init_size: usize) -> Self {
        let initial = Chunk::alloc(init_size, mem_tag, AllocFailStrategy::ExitOom);
        let (hwm, max, bytes) = if !initial.is_null() {
            unsafe { ((*initial).bottom(), (*initial).top(), (*initial).length()) }
        } else {
            (std::ptr::null_mut(), std::ptr::null_mut(), 0)
        };
        Self {
            mem_tag,
            tag,
            size_in_bytes: bytes,
            first: initial,
            chunk: initial,
            hwm,
            max,
        }
    }

    pub fn with_default_size(mem_tag: MemTag) -> Self {
        Self::new(mem_tag, ArenaTag::Other, Chunk::INIT_SIZE)
    }

    pub fn initialize_chunk_pool() {}
    pub fn start_chunk_pool_cleaner_task() {}

    #[inline]
    pub const fn mem_tag(&self) -> MemTag {
        self.mem_tag
    }

    #[inline]
    pub const fn tag(&self) -> ArenaTag {
        self.tag
    }

    #[inline]
    pub const fn hwm(&self) -> *mut u8 {
        self.hwm
    }

    #[inline]
    pub const fn max(&self) -> *mut u8 {
        self.max
    }

    #[inline]
    pub const fn size_in_bytes(&self) -> usize {
        self.size_in_bytes
    }

    #[inline]
    pub fn set_size_in_bytes(&mut self, size: usize) {
        self.size_in_bytes = size;
    }

    fn grow(&mut self, x: usize, failmode: AllocFailType) -> *mut u8 {
        let mut len = x.max(Chunk::DEFAULT_SIZE);
        if self.first.is_null() && x <= Chunk::INIT_SIZE {
            len = Chunk::INIT_SIZE;
        }
        let new_chunk = Chunk::alloc(len, self.mem_tag, failmode);
        if new_chunk.is_null() {
            return std::ptr::null_mut();
        }
        unsafe {
            if !self.chunk.is_null() {
                (*self.chunk).set_next(new_chunk);
            } else {
                self.first = new_chunk;
            }
            self.chunk = new_chunk;
            self.hwm = (*new_chunk).bottom();
            self.max = (*new_chunk).top();
            self.size_in_bytes += (*new_chunk).length();
            let result = self.hwm;
            self.hwm = self.hwm.add(x);
            result
        }
    }

    #[inline]
    fn internal_amalloc(&mut self, x: usize, failmode: AllocFailType) -> *mut u8 {
        debug_assert!(is_aligned(x, BYTES_PER_WORD), "misaligned size");
        if !self.hwm.is_null() && pointer_delta_bytes(self.max, self.hwm) >= x {
            let old = self.hwm;
            self.hwm = unsafe { self.hwm.add(x) };
            old
        } else {
            self.grow(x, failmode)
        }
    }

    /// Fast 64-bit aligned allocation from the arena (HotSpot `Arena::Amalloc`).
    #[inline]
    pub fn amalloc(&mut self, x: usize, failmode: AllocFailType) -> *mut u8 {
        let aligned = arena_align(x);
        self.internal_amalloc(aligned, failmode)
    }

    /// Word-aligned allocation from the arena (HotSpot `Arena::AmallocWords`).
    #[inline]
    pub fn amalloc_words(&mut self, x: usize, failmode: AllocFailType) -> *mut u8 {
        debug_assert!(is_aligned(x, BYTES_PER_WORD), "misaligned word size");
        self.internal_amalloc(x, failmode)
    }

    /// Fast LIFO free: reclaims memory if `[ptr, ptr + size)` is at the top of the current chunk.
    ///
    /// # Safety
    /// If non-null, `ptr` must point to a `size`-byte allocation in this arena.
    pub unsafe fn afree(&mut self, ptr: *mut u8, size: usize) -> bool {
        if ptr.is_null() {
            return true;
        }
        let aligned = arena_align(size);
        #[cfg(debug_assertions)]
        unsafe {
            std::ptr::write_bytes(ptr, BAD_RESOURCE_VALUE, size);
        }
        if ptr.wrapping_add(aligned) == self.hwm {
            self.hwm = ptr;
            true
        } else {
            false
        }
    }

    /// Reallocates `[old_ptr, old_ptr + old_size)` to `new_size` bytes (HotSpot `Arena::Arealloc`).
    ///
    /// # Safety
    /// `old_ptr` must be null or a valid allocation of `old_size` bytes from this arena.
    pub unsafe fn arealloc(
        &mut self,
        old_ptr: *mut u8,
        old_size: usize,
        new_size: usize,
        failmode: AllocFailType,
    ) -> *mut u8 {
        if new_size == 0 {
            unsafe {
                self.afree(old_ptr, old_size);
            }
            return std::ptr::null_mut();
        }
        if old_ptr.is_null() {
            return self.amalloc(new_size, failmode);
        }
        let c_old = arena_align(old_size);
        let c_new = arena_align(new_size);
        if c_new <= c_old {
            if old_ptr.wrapping_add(c_old) == self.hwm {
                self.hwm = old_ptr.wrapping_add(c_new);
            }
            return old_ptr;
        }
        // In-place expansion if at the top of the current chunk and enough room remains
        if old_ptr.wrapping_add(c_old) == self.hwm
            && pointer_delta_bytes(self.max, old_ptr) >= c_new
        {
            self.hwm = old_ptr.wrapping_add(c_new);
            return old_ptr;
        }
        let new_ptr = self.amalloc(c_new, failmode);
        if new_ptr.is_null() {
            return std::ptr::null_mut();
        }
        unsafe {
            std::ptr::copy_nonoverlapping(old_ptr, new_ptr, old_size);
        }
        new_ptr
    }

    /// Returns `true` if `ptr` falls inside any chunk owned by this arena.
    pub fn contains(&self, ptr: *const u8) -> bool {
        if ptr.is_null() {
            return false;
        }
        let mut cur = self.first;
        while !cur.is_null() {
            unsafe {
                let top = if cur == self.chunk {
                    self.hwm
                } else {
                    (*cur).top()
                };
                if (ptr as usize) >= ((*cur).bottom() as usize) && (ptr as usize) < (top as usize) {
                    return true;
                }
                cur = (*cur).next();
            }
        }
        false
    }

    /// Total bytes currently allocated across all chunks (HotSpot `Arena::used`).
    pub fn used(&self) -> usize {
        let mut sum = 0usize;
        let mut cur = self.first;
        while !cur.is_null() {
            unsafe {
                if cur == self.chunk {
                    sum += pointer_delta_bytes(self.hwm, (*cur).bottom());
                    break;
                } else {
                    sum += (*cur).length();
                }
                cur = (*cur).next();
            }
        }
        sum
    }

    /// Duplicates a byte string as a NUL-terminated buffer inside the arena.
    pub fn strdup(&mut self, s: &str) -> *mut u8 {
        let bytes = s.as_bytes();
        let ptr = self.amalloc(bytes.len() + 1, AllocFailStrategy::ExitOom);
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            ptr.add(bytes.len()).write(0);
        }
        ptr
    }

    /// Frees all chunks and resets the arena to empty.
    pub fn destruct_contents(&mut self) {
        if !self.first.is_null() {
            unsafe {
                Chunk::chop(self.first);
            }
        }
        self.first = std::ptr::null_mut();
        self.chunk = std::ptr::null_mut();
        self.hwm = std::ptr::null_mut();
        self.max = std::ptr::null_mut();
        self.size_in_bytes = 0;
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        self.destruct_contents();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_amalloc_afree_arealloc_and_grow() {
        let mut arena = Arena::new(MemTag::mtTest, ArenaTag::Comp, Chunk::TINY_SIZE);
        let p1 = arena.amalloc(32, AllocFailStrategy::ExitOom);
        assert!(!p1.is_null());
        assert!(arena.contains(p1));
        assert_eq!(arena.used(), 32);

        let p2 = arena.amalloc(64, AllocFailStrategy::ExitOom);
        assert!(arena.contains(p2));
        assert_eq!(arena.used(), 96);

        // LIFO afree reclaims p2
        unsafe {
            assert!(arena.afree(p2, 64));
        }
        assert_eq!(arena.used(), 32);

        // Non-LIFO afree returns false
        let p3 = arena.amalloc(16, AllocFailStrategy::ExitOom);
        unsafe {
            assert!(!arena.afree(p1, 32));
            // In-place grow via arealloc
            std::ptr::write_bytes(p3, 0x5A, 16);
            let p3_grown = arena.arealloc(p3, 16, 48, AllocFailStrategy::ExitOom);
            assert_eq!(p3_grown, p3);
            assert_eq!(p3_grown.read(), 0x5A);
        }

        // Force chunk growth beyond initial tiny chunk
        let big = arena.amalloc(4096, AllocFailStrategy::ExitOom);
        assert!(!big.is_null());
        assert!(arena.contains(big));
        assert!(arena.size_in_bytes() >= 4096);
    }
}
