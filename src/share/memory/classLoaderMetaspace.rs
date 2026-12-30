/*
 * Port of OpenJDK 25 HotSpot ClassLoaderMetaspace
 * (share/memory/classLoaderMetaspace.hpp / classLoaderMetaspace.cpp)
 *
 * Per-ClassLoaderData Metaspace owner holding a non-class `MetaspaceArena` and
 * an optional compressed-class `MetaspaceArena`, synchronized by a per-CLD mutex.
 */

use crate::share::memory::allocation::MetaWord;
use crate::share::memory::metaspace::metaspaceArena::MetaspaceArena;
use crate::share::memory::metaspace::metaspaceArenaGrowthPolicy::{
    ArenaGrowthPolicy, MetaspaceSpaceType,
};
use crate::share::memory::metaspace::metaspaceContext::MetaspaceContext;
use crate::share::memory::metaspace::metaspaceStatistics::ClmsStats;
use crate::share::memory::metaspace::runningCounters::RunningCounters;
use crate::share::memory::metaspaceUtils::MetadataType;
use parking_lot::Mutex;

/// Per-ClassLoaderData Metaspace manager (HotSpot `ClassLoaderMetaspace`).
pub struct ClassLoaderMetaspace {
    space_type: MetaspaceSpaceType,
    non_class_arena: Mutex<MetaspaceArena>,
    class_arena: Mutex<MetaspaceArena>,
}

impl ClassLoaderMetaspace {
    pub fn new(space_type: MetaspaceSpaceType, loader_name: impl Into<String>) -> Self {
        let base_name = loader_name.into();
        let non_class_policy = ArenaGrowthPolicy::policy_for_space_type(space_type, false);
        let class_policy = ArenaGrowthPolicy::policy_for_space_type(space_type, true);
        Self {
            space_type,
            non_class_arena: Mutex::new(MetaspaceArena::new(
                non_class_policy,
                format!("{base_name}:nonclass"),
            )),
            class_arena: Mutex::new(MetaspaceArena::new(
                class_policy,
                format!("{base_name}:class"),
            )),
        }
    }

    #[inline]
    pub const fn space_type(&self) -> MetaspaceSpaceType {
        self.space_type
    }

    /// Allocates `word_size` MetaWords from either the non-class or class arena.
    pub fn allocate(&self, word_size: usize, mdtype: MetadataType) -> *mut MetaWord {
        if word_size == 0 {
            return std::ptr::null_mut();
        }
        let is_class = matches!(mdtype, MetadataType::ClassType);
        let ctx = if is_class {
            MetaspaceContext::context_class()
        } else {
            MetaspaceContext::context_nonclass()
        };
        let mut cm = ctx.cm().lock();
        let p = if is_class {
            self.class_arena.lock().allocate(&mut cm, word_size)
        } else {
            self.non_class_arena.lock().allocate(&mut cm, word_size)
        };
        if !p.is_null() {
            RunningCounters::inc_used(is_class, word_size);
        }
        p
    }

    /// Returns a prematurely deallocated metadata block back to the arena's `FreeBlocks`.
    ///
    /// # Safety
    /// `ptr` must have been allocated from this `ClassLoaderMetaspace` with `word_size` and `is_class`.
    pub unsafe fn deallocate(&self, ptr: *mut MetaWord, word_size: usize, is_class: bool) {
        if ptr.is_null() || word_size == 0 {
            return;
        }
        unsafe {
            if is_class {
                self.class_arena.lock().deallocate(ptr, word_size);
            } else {
                self.non_class_arena.lock().deallocate(ptr, word_size);
            }
        }
    }

    pub fn used_words(&self) -> usize {
        self.non_class_arena.lock().used_words() + self.class_arena.lock().used_words()
    }

    pub fn committed_words(&self) -> usize {
        self.non_class_arena.lock().committed_words() + self.class_arena.lock().committed_words()
    }

    pub fn reserved_words(&self) -> usize {
        self.non_class_arena.lock().reserved_words() + self.class_arena.lock().reserved_words()
    }

    /// Populates `out` with arena free-block and usage statistics.
    pub fn add_to_statistics(&self, out: &mut ClmsStats) {
        let nc = self.non_class_arena.lock();
        out.arena_stats_nonclass.free_blocks_num += nc.free_blocks_count();
        out.arena_stats_nonclass.free_blocks_word_size += nc.free_blocks_word_size();

        let cl = self.class_arena.lock();
        out.arena_stats_class.free_blocks_num += cl.free_blocks_count();
        out.arena_stats_class.free_blocks_word_size += cl.free_blocks_word_size();
    }
}

impl Drop for ClassLoaderMetaspace {
    fn drop(&mut self) {
        let nc_used = {
            let mut cm = MetaspaceContext::context_nonclass().cm().lock();
            let mut arena = self.non_class_arena.lock();
            let u = arena.used_words();
            arena.destroy(&mut cm);
            u
        };
        if nc_used > 0 {
            RunningCounters::dec_used(false, nc_used);
        }

        let cl_used = {
            let mut cm = MetaspaceContext::context_class().cm().lock();
            let mut arena = self.class_arena.lock();
            let u = arena.used_words();
            arena.destroy(&mut cm);
            u
        };
        if cl_used > 0 {
            RunningCounters::dec_used(true, cl_used);
        }
    }
}
