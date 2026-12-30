/*
 * Port of OpenJDK 25 HotSpot metaspace::ArenaGrowthPolicy
 * (share/memory/metaspace/metaspaceArenaGrowthPolicy.hpp / .cpp)
 *
 * Encodes the chunk-level growth progression for MetaspaceArenas according to
 * `MetaspaceType` (Standard, Boot, Reflection, ClassMirrorHolder) and space
 * kind (class vs non-class).
 */

use crate::share::memory::metaspace::chunklevel::{
    ChunkLevel, CHUNK_LEVEL_128K, CHUNK_LEVEL_16K, CHUNK_LEVEL_1K, CHUNK_LEVEL_256K,
    CHUNK_LEVEL_2K, CHUNK_LEVEL_4K, CHUNK_LEVEL_4M, CHUNK_LEVEL_512K, CHUNK_LEVEL_64K,
    CHUNK_LEVEL_8K,
};

/// Space type classification (mirrors `Metaspace::MetaspaceType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MetaspaceSpaceType {
    #[default]
    StandardMetaspaceType,
    BootMetaspaceType,
    ClassMirrorHolderMetaspaceType,
    ReflectionMetaspaceType,
}

/// Growth progression table for a `MetaspaceArena` (HotSpot `ArenaGrowthPolicy`).
#[derive(Clone, Copy, Debug)]
pub struct ArenaGrowthPolicy {
    entries: &'static [ChunkLevel],
}

// Growth tables ported directly from HotSpot 25 `metaspaceArenaGrowthPolicy.cpp`
static STANDARD_NONCLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_4K,
    CHUNK_LEVEL_4K,
    CHUNK_LEVEL_4K,
    CHUNK_LEVEL_8K,
    CHUNK_LEVEL_16K,
    CHUNK_LEVEL_32K_CONST,
    CHUNK_LEVEL_64K,
    CHUNK_LEVEL_128K,
    CHUNK_LEVEL_256K,
    CHUNK_LEVEL_512K,
];

const CHUNK_LEVEL_32K_CONST: ChunkLevel =
    crate::share::memory::metaspace::chunklevel::CHUNK_LEVEL_32K;

static STANDARD_CLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_2K,
    CHUNK_LEVEL_2K,
    CHUNK_LEVEL_4K,
    CHUNK_LEVEL_8K,
    CHUNK_LEVEL_16K,
    CHUNK_LEVEL_32K_CONST,
    CHUNK_LEVEL_64K,
    CHUNK_LEVEL_128K,
    CHUNK_LEVEL_256K,
];

static BOOT_NONCLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_4M,
    CHUNK_LEVEL_512K,
    CHUNK_LEVEL_256K,
];

static BOOT_CLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_256K,
    CHUNK_LEVEL_128K,
];

static REFLECTION_NONCLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_2K,
    CHUNK_LEVEL_1K,
];

static REFLECTION_CLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_1K,
];

static ANON_NONCLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_1K,
];

static ANON_CLASS_STEPS: &[ChunkLevel] = &[
    CHUNK_LEVEL_1K,
];

impl ArenaGrowthPolicy {
    pub const fn new(entries: &'static [ChunkLevel]) -> Self {
        assert!(!entries.is_empty(), "ArenaGrowthPolicy must not be empty");
        Self { entries }
    }

    /// Returns the chunk level for the `num_allocated`-th chunk allocation.
    /// Once past the table end, repeats the final entry indefinitely.
    #[inline]
    pub const fn get_level_at_step(&self, num_allocated: usize) -> ChunkLevel {
        if num_allocated >= self.entries.len() {
            self.entries[self.entries.len() - 1]
        } else {
            self.entries[num_allocated]
        }
    }

    /// Returns the standard HotSpot 25 growth policy for `(space_type, is_class)`.
    pub const fn policy_for_space_type(
        space_type: MetaspaceSpaceType,
        is_class: bool,
    ) -> Self {
        match (space_type, is_class) {
            (MetaspaceSpaceType::StandardMetaspaceType, false) => {
                Self::new(STANDARD_NONCLASS_STEPS)
            }
            (MetaspaceSpaceType::StandardMetaspaceType, true) => Self::new(STANDARD_CLASS_STEPS),
            (MetaspaceSpaceType::BootMetaspaceType, false) => Self::new(BOOT_NONCLASS_STEPS),
            (MetaspaceSpaceType::BootMetaspaceType, true) => Self::new(BOOT_CLASS_STEPS),
            (MetaspaceSpaceType::ReflectionMetaspaceType, false) => {
                Self::new(REFLECTION_NONCLASS_STEPS)
            }
            (MetaspaceSpaceType::ReflectionMetaspaceType, true) => {
                Self::new(REFLECTION_CLASS_STEPS)
            }
            (MetaspaceSpaceType::ClassMirrorHolderMetaspaceType, false) => {
                Self::new(ANON_NONCLASS_STEPS)
            }
            (MetaspaceSpaceType::ClassMirrorHolderMetaspaceType, true) => {
                Self::new(ANON_CLASS_STEPS)
            }
        }
    }
}
