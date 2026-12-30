/*
 * Port of OpenJDK 25 HotSpot AbstractICache / ICache (share/runtime/icache.hpp / icache.cpp)
 *
 * Instruction cache invalidation support for JIT-emitted code buffers.
 */

use std::sync::atomic::{AtomicBool, Ordering, fence};

static ICACHE_INITIALIZED: AtomicBool = AtomicBool::new(false);

pub struct AbstractICache;

impl AbstractICache {
    pub const LINE_SIZE: usize = 64;
    pub const LOG2_LINE_SIZE: usize = 6;

    pub fn initialize() {
        ICACHE_INITIALIZED.store(true, Ordering::Release);
    }

    pub fn is_initialized() -> bool {
        ICACHE_INITIALIZED.load(Ordering::Acquire)
    }

    /// Invalidates a single instruction cache word at `addr`.
    pub fn invalidate_word(addr: *mut u8) {
        Self::invalidate_range(addr, std::mem::size_of::<usize>());
    }

    /// Invalidates instruction cache lines covering `[addr, addr + nbytes)`.
    pub fn invalidate_range(addr: *mut u8, nbytes: usize) {
        if addr.is_null() || nbytes == 0 {
            return;
        }
        // On x86_64, I-cache is coherent with D-cache; a full fence serializes pipeline fetch.
        fence(Ordering::SeqCst);
    }
}

pub type ICache = AbstractICache;

/// RAII helper mirroring `ICacheInvalidationContext`.
pub struct ICacheInvalidationContext {
    base: *mut u8,
    size: usize,
}

impl ICacheInvalidationContext {
    pub fn new(base: *mut u8, size: usize) -> Self {
        Self { base, size }
    }
}

impl Drop for ICacheInvalidationContext {
    fn drop(&mut self) {
        ICache::invalidate_range(self.base, self.size);
    }
}
