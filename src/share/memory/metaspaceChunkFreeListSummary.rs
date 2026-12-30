/*
 * Port of OpenJDK 25 HotSpot MetaspaceChunkFreeListSummary
 * (share/memory/metaspaceChunkFreeListSummary.hpp)
 *
 * Summary of free Metachunks categorized by size bucket for JFR events
 * and diagnostics.
 */

/// Summary of free chunks in a `ChunkManager` (HotSpot `MetaspaceChunkFreeListSummary`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MetaspaceChunkFreeListSummary {
    num_specialized_chunks: usize,
    num_small_chunks: usize,
    num_medium_chunks: usize,
    num_humongous_chunks: usize,
    specialized_chunks_size_in_bytes: usize,
    small_chunks_size_in_bytes: usize,
    medium_chunks_size_in_bytes: usize,
    humongous_chunks_size_in_bytes: usize,
}

impl MetaspaceChunkFreeListSummary {
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        num_specialized_chunks: usize,
        num_small_chunks: usize,
        num_medium_chunks: usize,
        num_humongous_chunks: usize,
        specialized_chunks_size_in_bytes: usize,
        small_chunks_size_in_bytes: usize,
        medium_chunks_size_in_bytes: usize,
        humongous_chunks_size_in_bytes: usize,
    ) -> Self {
        Self {
            num_specialized_chunks,
            num_small_chunks,
            num_medium_chunks,
            num_humongous_chunks,
            specialized_chunks_size_in_bytes,
            small_chunks_size_in_bytes,
            medium_chunks_size_in_bytes,
            humongous_chunks_size_in_bytes,
        }
    }

    #[inline]
    pub const fn num_specialized_chunks(&self) -> usize {
        self.num_specialized_chunks
    }

    #[inline]
    pub const fn num_small_chunks(&self) -> usize {
        self.num_small_chunks
    }

    #[inline]
    pub const fn num_medium_chunks(&self) -> usize {
        self.num_medium_chunks
    }

    #[inline]
    pub const fn num_humongous_chunks(&self) -> usize {
        self.num_humongous_chunks
    }

    #[inline]
    pub const fn specialized_chunks_size_in_bytes(&self) -> usize {
        self.specialized_chunks_size_in_bytes
    }

    #[inline]
    pub const fn small_chunks_size_in_bytes(&self) -> usize {
        self.small_chunks_size_in_bytes
    }

    #[inline]
    pub const fn medium_chunks_size_in_bytes(&self) -> usize {
        self.medium_chunks_size_in_bytes
    }

    #[inline]
    pub const fn humongous_chunks_size_in_bytes(&self) -> usize {
        self.humongous_chunks_size_in_bytes
    }
}
