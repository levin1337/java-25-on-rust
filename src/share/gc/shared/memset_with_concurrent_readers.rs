/*
 * Port of OpenJDK 25 HotSpot gc/shared/memset_with_concurrent_readers
 * (share/gc/shared/memset_with_concurrent_readers.hpp / memset_with_concurrent_readers.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/memset_with_concurrent_readers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemsetWithConcurrentReaders;

impl MemsetWithConcurrentReaders {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/memset_with_concurrent_readers";
}