/*
 * Port of OpenJDK 25 HotSpot ConcurrentHashTableTasks
 * (share/utilities/concurrentHashTableTasks.hpp)
 */

/// Bulk grow / delete / scan task descriptors for `ConcurrentHashTable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConcurrentHashTableTaskKind {
    Grow,
    BulkDelete,
    Scan,
}
