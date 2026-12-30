/*
 * Port of OpenJDK 25 HotSpot metaspace chunklevel
 * (share/memory/metaspace/chunklevel.hpp / chunklevel.cpp)
 *
 * Binary buddy chunk levels for Elastic Metaspace:
 *   level 0  (ROOT_CHUNK_LEVEL)    = 16 MB
 *   level 1                        = 8 MB
 *   level 2                        = 4 MB
 *   ...
 *   level 14 (HIGHEST_CHUNK_LEVEL) = 1 KB
 */

use crate::share::memory::allocation::{BYTES_PER_WORD, K, M};

/// Signed chunk level type (HotSpot `metaspace::chunklevel_t`).
pub type ChunkLevel = i8;

pub const MAX_CHUNK_BYTE_SIZE: usize = 16 * M;
pub const NUM_CHUNK_LEVELS: usize = 15;
pub const MIN_CHUNK_BYTE_SIZE: usize = MAX_CHUNK_BYTE_SIZE >> (NUM_CHUNK_LEVELS - 1);

pub const MIN_CHUNK_WORD_SIZE: usize = MIN_CHUNK_BYTE_SIZE / BYTES_PER_WORD;
pub const MAX_CHUNK_WORD_SIZE: usize = MAX_CHUNK_BYTE_SIZE / BYTES_PER_WORD;

pub const ROOT_CHUNK_LEVEL: ChunkLevel = 0;
pub const LOWEST_CHUNK_LEVEL: ChunkLevel = 0;
pub const HIGHEST_CHUNK_LEVEL: ChunkLevel = (NUM_CHUNK_LEVELS as ChunkLevel) - 1;
pub const INVALID_CHUNK_LEVEL: ChunkLevel = -1;

// Exact level shorthands matching HotSpot 25 `chunklevel.hpp`
pub const CHUNK_LEVEL_16M: ChunkLevel = ROOT_CHUNK_LEVEL;
pub const CHUNK_LEVEL_8M: ChunkLevel = ROOT_CHUNK_LEVEL + 1;
pub const CHUNK_LEVEL_4M: ChunkLevel = ROOT_CHUNK_LEVEL + 2;
pub const CHUNK_LEVEL_2M: ChunkLevel = ROOT_CHUNK_LEVEL + 3;
pub const CHUNK_LEVEL_1M: ChunkLevel = ROOT_CHUNK_LEVEL + 4;
pub const CHUNK_LEVEL_512K: ChunkLevel = ROOT_CHUNK_LEVEL + 5;
pub const CHUNK_LEVEL_256K: ChunkLevel = ROOT_CHUNK_LEVEL + 6;
pub const CHUNK_LEVEL_128K: ChunkLevel = ROOT_CHUNK_LEVEL + 7;
pub const CHUNK_LEVEL_64K: ChunkLevel = ROOT_CHUNK_LEVEL + 8;
pub const CHUNK_LEVEL_32K: ChunkLevel = ROOT_CHUNK_LEVEL + 9;
pub const CHUNK_LEVEL_16K: ChunkLevel = ROOT_CHUNK_LEVEL + 10;
pub const CHUNK_LEVEL_8K: ChunkLevel = ROOT_CHUNK_LEVEL + 11;
pub const CHUNK_LEVEL_4K: ChunkLevel = ROOT_CHUNK_LEVEL + 12;
pub const CHUNK_LEVEL_2K: ChunkLevel = ROOT_CHUNK_LEVEL + 13;
pub const CHUNK_LEVEL_1K: ChunkLevel = ROOT_CHUNK_LEVEL + 14;

/// Returns `true` if `level` is within `[LOWEST_CHUNK_LEVEL, HIGHEST_CHUNK_LEVEL]`.
#[inline]
pub const fn is_valid_level(level: ChunkLevel) -> bool {
    level >= LOWEST_CHUNK_LEVEL && level <= HIGHEST_CHUNK_LEVEL
}

/// Asserts `level` is a valid chunk level.
#[inline]
pub fn check_valid_level(level: ChunkLevel) {
    debug_assert!(is_valid_level(level), "invalid chunk level ({level})");
}

/// Returns the chunk size in bytes for `level`.
#[inline]
pub const fn byte_size_for_level(level: ChunkLevel) -> usize {
    MAX_CHUNK_BYTE_SIZE >> (level as usize)
}

/// Returns the chunk size in `MetaWord`s for `level`.
#[inline]
pub const fn word_size_for_level(level: ChunkLevel) -> usize {
    byte_size_for_level(level) / BYTES_PER_WORD
}

/// Given an arbitrary `word_size`, returns the highest (smallest-size) chunk level
/// able to hold `word_size`, or `INVALID_CHUNK_LEVEL` if `word_size > MAX_CHUNK_WORD_SIZE`.
pub const fn level_fitting_word_size(word_size: usize) -> ChunkLevel {
    if word_size > MAX_CHUNK_WORD_SIZE {
        return INVALID_CHUNK_LEVEL;
    }
    if word_size <= MIN_CHUNK_WORD_SIZE {
        return HIGHEST_CHUNK_LEVEL;
    }
    let mut lvl = HIGHEST_CHUNK_LEVEL;
    while lvl >= LOWEST_CHUNK_LEVEL {
        if word_size_for_level(lvl) >= word_size {
            return lvl;
        }
        lvl -= 1;
    }
    INVALID_CHUNK_LEVEL
}

/// Formats a chunk level size (e.g. `"4m"`, `"64k"`, `"1k"`).
pub fn format_chunk_size(lvl: ChunkLevel) -> String {
    if !is_valid_level(lvl) {
        return "invalid".to_string();
    }
    let bytes = byte_size_for_level(lvl);
    if bytes >= M {
        format!("{}m", bytes / M)
    } else {
        format!("{}k", bytes / K)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunklevel_sizes_and_fitting() {
        assert_eq!(MIN_CHUNK_BYTE_SIZE, 1024);
        assert_eq!(MAX_CHUNK_BYTE_SIZE, 16 * 1024 * 1024);
        assert_eq!(CHUNK_LEVEL_1K, HIGHEST_CHUNK_LEVEL);
        assert_eq!(CHUNK_LEVEL_16M, ROOT_CHUNK_LEVEL);
        assert_eq!(byte_size_for_level(CHUNK_LEVEL_4M), 4 * M);
        assert_eq!(byte_size_for_level(CHUNK_LEVEL_64K), 64 * K);
        assert_eq!(byte_size_for_level(CHUNK_LEVEL_1K), K);

        // Fitting word sizes
        assert_eq!(level_fitting_word_size(1), CHUNK_LEVEL_1K);
        assert_eq!(level_fitting_word_size(MIN_CHUNK_WORD_SIZE), CHUNK_LEVEL_1K);
        assert_eq!(level_fitting_word_size(MIN_CHUNK_WORD_SIZE + 1), CHUNK_LEVEL_2K);
        assert_eq!(level_fitting_word_size(MAX_CHUNK_WORD_SIZE), CHUNK_LEVEL_16M);
        assert_eq!(level_fitting_word_size(MAX_CHUNK_WORD_SIZE + 1), INVALID_CHUNK_LEVEL);
        assert_eq!(format_chunk_size(CHUNK_LEVEL_4M), "4m");
        assert_eq!(format_chunk_size(CHUNK_LEVEL_1K), "1k");
    }
}
