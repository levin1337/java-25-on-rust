/*
 * Port of OpenJDK 25 HotSpot metaspace test helpers
 * (share/memory/metaspace/testHelpers.hpp / testHelpers.cpp)
 *
 * Provides `MetaspaceTestContext` and `MetaspaceTestArena` for isolated unit
 * testing of the Elastic Metaspace allocator without touching global state.
 */

use crate::share::memory::allocation::MetaWord;
use crate::share::memory::metaspace::chunklevel::MAX_CHUNK_WORD_SIZE;
use crate::share::memory::metaspace::chunkManager::ChunkManager;
use crate::share::memory::metaspace::metaspaceArena::MetaspaceArena;
use crate::share::memory::metaspace::metaspaceArenaGrowthPolicy::{
    ArenaGrowthPolicy, MetaspaceSpaceType,
};
use crate::share::memory::metaspace::virtualSpaceList::VirtualSpaceList;

/// Isolated Elastic Metaspace context for unit tests (HotSpot `MetaspaceTestContext`).
pub struct MetaspaceTestContext {
    cm: ChunkManager,
}

impl MetaspaceTestContext {
    pub fn new(name: &'static str, commit_limit_words: usize) -> Self {
        let vslist = VirtualSpaceList::new_expandable_with_node_size(name, MAX_CHUNK_WORD_SIZE);
        Self {
            cm: ChunkManager::new(name, vslist, commit_limit_words),
        }
    }

    #[inline]
    pub fn cm(&self) -> &ChunkManager {
        &self.cm
    }

    #[inline]
    pub fn cm_mut(&mut self) -> &mut ChunkManager {
        &mut self.cm
    }

    pub fn create_arena(&self, space_type: MetaspaceSpaceType) -> MetaspaceTestArena {
        let policy = ArenaGrowthPolicy::policy_for_space_type(space_type, false);
        MetaspaceTestArena {
            arena: MetaspaceArena::new(policy, "test-arena"),
        }
    }

    pub fn purge_area(&mut self) -> usize {
        self.cm.purge()
    }

    pub fn committed_words(&self) -> usize {
        self.cm.limiter().committed_words()
    }

    pub fn reserved_words(&self) -> usize {
        self.cm.vslist().reserved_words()
    }
}

/// Test wrapper around `MetaspaceArena` (HotSpot `MetaspaceTestArena`).
pub struct MetaspaceTestArena {
    arena: MetaspaceArena,
}

impl MetaspaceTestArena {
    pub fn allocate(&mut self, ctx: &mut MetaspaceTestContext, word_size: usize) -> *mut MetaWord {
        self.arena.allocate(ctx.cm_mut(), word_size)
    }

    /// # Safety
    /// `p` must have been allocated from this arena with `word_size` words.
    pub unsafe fn deallocate(&mut self, p: *mut MetaWord, word_size: usize) {
        unsafe {
            self.arena.deallocate(p, word_size);
        }
    }

    pub fn destroy(&mut self, ctx: &mut MetaspaceTestContext) {
        self.arena.destroy(ctx.cm_mut());
    }

    pub fn used_words(&self) -> usize {
        self.arena.used_words()
    }
}
