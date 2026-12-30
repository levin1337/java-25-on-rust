/*
 * Port of OpenJDK 25 HotSpot metaspace::InternalStats
 * (share/memory/metaspace/internalStats.hpp / internalStats.cpp)
 *
 * Process-wide atomic diagnostic counters for Elastic Metaspace operations.
 */

use std::sync::atomic::{AtomicU64, Ordering};

macro_rules! define_stats {
    ($(($static_name:ident, $inc_fn:ident, $get_fn:ident)),* $(,)?) => {
        $(
            static $static_name: AtomicU64 = AtomicU64::new(0);
        )*

        impl InternalStats {
            $(
                #[inline]
                pub fn $inc_fn() {
                    $static_name.fetch_add(1, Ordering::Relaxed);
                }

                #[inline]
                pub fn $get_fn() -> u64 {
                    $static_name.load(Ordering::Relaxed)
                }
            )*
        }
    };
}

/// Global internal statistics for Elastic Metaspace (HotSpot `metaspace::InternalStats`).
pub struct InternalStats;

define_stats!(
    (NUM_VSNODES_BIRTHS, inc_num_vsnodes_births, num_vsnodes_births),
    (NUM_VSNODES_DEATHS, inc_num_vsnodes_deaths, num_vsnodes_deaths),
    (NUM_SPACE_COMMITTED, inc_num_space_committed, num_space_committed),
    (NUM_SPACE_UNCOMMITTED, inc_num_space_uncommitted, num_space_uncommitted),
    (NUM_CHUNKS_RETURNED_TO_FREELIST, inc_num_chunks_returned_to_freelist, num_chunks_returned_to_freelist),
    (NUM_CHUNKS_TAKEN_FROM_FREELIST, inc_num_chunks_taken_from_freelist, num_chunks_taken_from_freelist),
    (NUM_CHUNK_MERGES, inc_num_chunk_merges, num_chunk_merges),
    (NUM_CHUNK_SPLITS, inc_num_chunk_splits, num_chunk_splits),
    (NUM_CHUNKS_ENLARGED, inc_num_chunks_enlarged, num_chunks_enlarged),
    (NUM_INCONSISTENT_STATS, inc_num_inconsistent_stats, num_inconsistent_stats),
    (NUM_ARENA_BIRTHS, inc_num_arena_births, num_arena_births),
    (NUM_ARENA_DEATHS, inc_num_arena_deaths, num_arena_deaths),
    (NUM_VSNODES_PURGED, inc_num_vsnodes_purged, num_vsnodes_purged),
    (NUM_ALLOCS, inc_num_allocs, num_allocs),
    (NUM_DEALLOCS, inc_num_deallocs, num_deallocs),
    (NUM_ALLOCS_FROM_DEALLOCATED_BLOCKS, inc_num_allocs_from_deallocated_blocks, num_allocs_from_deallocated_blocks),
    (NUM_CHUNKS_RETIRED, inc_num_chunks_retired, num_chunks_retired),
);

impl InternalStats {
    pub fn format_all() -> String {
        format!(
            "Internal statistics:\n\
             num_allocs_failed_limit: 0\n\
             num_arena_births: {}\n\
             num_arena_deaths: {}\n\
             num_vsnodes_births: {}\n\
             num_vsnodes_deaths: {}\n\
             num_space_committed: {}\n\
             num_space_uncommitted: {}\n\
             num_chunks_returned_to_freelist: {}\n\
             num_chunks_taken_from_freelist: {}\n\
             num_chunk_merges: {}\n\
             num_chunk_splits: {}\n\
             num_chunks_enlarged: {}\n\
             num_allocs: {}\n\
             num_deallocs: {}\n\
             num_allocs_from_deallocated_blocks: {}",
            Self::num_arena_births(),
            Self::num_arena_deaths(),
            Self::num_vsnodes_births(),
            Self::num_vsnodes_deaths(),
            Self::num_space_committed(),
            Self::num_space_uncommitted(),
            Self::num_chunks_returned_to_freelist(),
            Self::num_chunks_taken_from_freelist(),
            Self::num_chunk_merges(),
            Self::num_chunk_splits(),
            Self::num_chunks_enlarged(),
            Self::num_allocs(),
            Self::num_deallocs(),
            Self::num_allocs_from_deallocated_blocks(),
        )
    }
}
