/*
 * Port of OpenJDK 25 HotSpot metaspace::Settings
 * (share/memory/metaspace/metaspaceSettings.hpp / metaspaceSettings.cpp)
 */

use crate::share::memory::allocation::{BYTES_PER_WORD, K};
use crate::share::memory::metaspace::chunklevel::MAX_CHUNK_WORD_SIZE;

/// Global Elastic Metaspace tuning constants (HotSpot `metaspace::Settings`).
pub struct Settings;

impl Settings {
    /// Granularity in bytes at which Metaspace commits/uncommits backing memory (64 KB).
    pub const COMMIT_GRANULE_BYTES: usize = 64 * K;

    /// Granularity in MetaWords.
    pub const COMMIT_GRANULE_WORDS: usize = Self::COMMIT_GRANULE_BYTES / BYTES_PER_WORD;

    /// Default virtual space node size in MetaWords (64 MB on 64-bit, 16 MB on 32-bit).
    #[cfg(target_pointer_width = "64")]
    pub const VIRTUAL_SPACE_NODE_DEFAULT_WORD_SIZE: usize = MAX_CHUNK_WORD_SIZE * 4;
    #[cfg(not(target_pointer_width = "64"))]
    pub const VIRTUAL_SPACE_NODE_DEFAULT_WORD_SIZE: usize = MAX_CHUNK_WORD_SIZE;

    /// Alignment of a VirtualSpaceNode base address in MetaWords (1 root chunk = 16 MB).
    pub const VIRTUAL_SPACE_NODE_RESERVE_ALIGNMENT_WORDS: usize = MAX_CHUNK_WORD_SIZE;

    /// Whether MetaspaceArena attempts in-place chunk enlargement before allocating a new chunk.
    pub const ENLARGE_CHUNKS_IN_PLACE: bool = true;

    #[inline]
    pub const fn commit_granule_bytes() -> usize {
        Self::COMMIT_GRANULE_BYTES
    }

    #[inline]
    pub const fn commit_granule_words() -> usize {
        Self::COMMIT_GRANULE_WORDS
    }

    #[inline]
    pub const fn virtual_space_node_default_word_size() -> usize {
        Self::VIRTUAL_SPACE_NODE_DEFAULT_WORD_SIZE
    }

    #[inline]
    pub const fn virtual_space_node_reserve_alignment_words() -> usize {
        Self::VIRTUAL_SPACE_NODE_RESERVE_ALIGNMENT_WORDS
    }

    #[inline]
    pub const fn enlarge_chunks_in_place() -> bool {
        Self::ENLARGE_CHUNKS_IN_PLACE
    }

    pub fn ergo_initialize() {}

    pub fn format_settings() -> String {
        format!(
            "Metaspace Settings:\n  commit_granule_bytes: {}\n  commit_granule_words: {}\n  virtual_space_node_default_word_size: {}\n  enlarge_chunks_in_place: {}",
            Self::COMMIT_GRANULE_BYTES,
            Self::COMMIT_GRANULE_WORDS,
            Self::VIRTUAL_SPACE_NODE_DEFAULT_WORD_SIZE,
            Self::ENLARGE_CHUNKS_IN_PLACE
        )
    }
}
