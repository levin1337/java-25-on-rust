/*
 * Port of OpenJDK 25 HotSpot metaspace::ChunkHeaderPool
 * (share/memory/metaspace/chunkHeaderPool.hpp / chunkHeaderPool.cpp)
 *
 * Slab-backed pool of reusable `Metachunk` headers. Dead headers from buddy
 * merges are recycled onto a freelist instead of freed back to the OS.
 */

use crate::share::memory::metaspace::counters::SizeCounter;
use crate::share::memory::metaspace::metachunk::Metachunk;
use parking_lot::Mutex;
use std::sync::OnceLock;

const SLAB_CAPACITY: usize = 128;

struct Slab {
    elems: Box<[Metachunk; SLAB_CAPACITY]>,
    top: usize,
}

impl Slab {
    fn new() -> Self {
        Self {
            elems: Box::new(std::array::from_fn(|_| Metachunk::new())),
            top: 0,
        }
    }

    fn alloc(&mut self) -> Option<*mut Metachunk> {
        if self.top < SLAB_CAPACITY {
            let ptr = &mut self.elems[self.top] as *mut Metachunk;
            self.top += 1;
            Some(ptr)
        } else {
            None
        }
    }
}

/// Pool of `Metachunk` headers (HotSpot `metaspace::ChunkHeaderPool`).
pub struct ChunkHeaderPool {
    slabs: Vec<Slab>,
    freelist: *mut Metachunk,
    num_handed_out: SizeCounter,
    freelist_size: SizeCounter,
}

unsafe impl Send for ChunkHeaderPool {}

static GLOBAL_POOL: OnceLock<Mutex<ChunkHeaderPool>> = OnceLock::new();

impl Default for ChunkHeaderPool {
    fn default() -> Self {
        Self::new()
    }
}

impl ChunkHeaderPool {
    pub fn new() -> Self {
        Self {
            slabs: Vec::new(),
            freelist: std::ptr::null_mut(),
            num_handed_out: SizeCounter::new(),
            freelist_size: SizeCounter::new(),
        }
    }

    /// Global singleton `ChunkHeaderPool` (HotSpot `ChunkHeaderPool::pool()`).
    pub fn global() -> &'static Mutex<ChunkHeaderPool> {
        GLOBAL_POOL.get_or_init(|| Mutex::new(ChunkHeaderPool::new()))
    }

    /// Allocates a fresh or recycled `Metachunk` header.
    pub fn allocate_chunk_header(&mut self) -> *mut Metachunk {
        if !self.freelist.is_null() {
            let c = self.freelist;
            unsafe {
                self.freelist = (*c).next;
                (*c).clear();
            }
            self.freelist_size.decrement();
            self.num_handed_out.increment();
            return c;
        }

        if let Some(last) = self.slabs.last_mut() {
            if let Some(ptr) = last.alloc() {
                self.num_handed_out.increment();
                return ptr;
            }
        }

        let mut slab = Slab::new();
        let ptr = slab.alloc().expect("fresh slab must have capacity");
        self.slabs.push(slab);
        self.num_handed_out.increment();
        ptr
    }

    /// Returns a dead `Metachunk` header to the freelist for reuse.
    ///
    /// # Safety
    /// `c` must have been allocated from this pool and must not be referenced elsewhere.
    pub unsafe fn return_chunk_header(&mut self, c: *mut Metachunk) {
        debug_assert!(!c.is_null());
        unsafe {
            (*c).set_dead();
            (*c).prev = std::ptr::null_mut();
            (*c).next = self.freelist;
            (*c).prev_in_vs = std::ptr::null_mut();
            (*c).next_in_vs = std::ptr::null_mut();
        }
        self.freelist = c;
        self.freelist_size.increment();
        self.num_handed_out.decrement();
    }

    #[inline]
    pub const fn used(&self) -> usize {
        self.num_handed_out.get()
    }

    #[inline]
    pub const fn freelist_size(&self) -> usize {
        self.freelist_size.get()
    }

    #[inline]
    pub fn num_slabs(&self) -> usize {
        self.slabs.len()
    }

    #[inline]
    pub fn memory_footprint_words(&self) -> usize {
        let bytes = self.slabs.len() * std::mem::size_of::<Slab>();
        bytes / std::mem::size_of::<usize>()
    }
}
