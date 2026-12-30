/*
 * Port of OpenJDK 25 HotSpot metaspace::MetaspaceContext
 * (share/memory/metaspace/metaspaceContext.hpp / metaspaceContext.cpp)
 *
 * Self-contained Elastic Metaspace instance pairing a `VirtualSpaceList`,
 * `ChunkManager`, and `CommitLimiter`. Used for both the global non-class
 * and compressed-class metaspace contexts as well as isolated test contexts.
 */

use crate::share::memory::metaspace::chunkManager::ChunkManager;
use crate::share::memory::metaspace::virtualSpaceList::VirtualSpaceList;
use crate::share::memory::reservedSpace::ReservedSpace;
use parking_lot::Mutex;
use std::sync::OnceLock;

/// Self-contained Elastic Metaspace context (HotSpot `metaspace::MetaspaceContext`).
pub struct MetaspaceContext {
    name: &'static str,
    cm: Mutex<ChunkManager>,
}

static NONCLASS_CONTEXT: OnceLock<MetaspaceContext> = OnceLock::new();
static CLASS_CONTEXT: OnceLock<MetaspaceContext> = OnceLock::new();

impl MetaspaceContext {
    /// Creates an expandable `MetaspaceContext` (used for non-class metaspace).
    pub fn create_expandable_context(name: &'static str, commit_limit_words: usize) -> Self {
        let vslist = VirtualSpaceList::new_expandable(name);
        let cm = ChunkManager::new(name, vslist, commit_limit_words);
        Self {
            name,
            cm: Mutex::new(cm),
        }
    }

    /// Creates a non-expandable `MetaspaceContext` over a fixed `ReservedSpace`
    /// (used for compressed class space).
    pub fn create_nonexpandable_context(
        name: &'static str,
        rs: ReservedSpace,
        commit_limit_words: usize,
    ) -> Self {
        let vslist = VirtualSpaceList::new_nonexpandable(name, rs);
        let cm = ChunkManager::new(name, vslist, commit_limit_words);
        Self {
            name,
            cm: Mutex::new(cm),
        }
    }

    #[inline]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    #[inline]
    pub fn cm(&self) -> &Mutex<ChunkManager> {
        &self.cm
    }

    /// Initializes or retrieves the global non-class `MetaspaceContext`.
    pub fn context_nonclass() -> &'static Self {
        NONCLASS_CONTEXT.get_or_init(|| Self::create_expandable_context("non-class-space", 0))
    }

    /// Initializes or retrieves the global compressed class `MetaspaceContext`.
    pub fn context_class() -> &'static Self {
        CLASS_CONTEXT.get_or_init(|| Self::create_expandable_context("class-space", 0))
    }

    pub fn initialize_nonclass_space_context(commit_limit_words: usize) -> &'static Self {
        NONCLASS_CONTEXT
            .get_or_init(|| Self::create_expandable_context("non-class-space", commit_limit_words))
    }

    pub fn initialize_class_space_context(
        rs: ReservedSpace,
        commit_limit_words: usize,
    ) -> &'static Self {
        CLASS_CONTEXT.get_or_init(|| {
            Self::create_nonexpandable_context("class-space", rs, commit_limit_words)
        })
    }

    pub fn purge(&self) -> usize {
        self.cm.lock().purge()
    }
}
