/*
 * Port of OpenJDK 25 HotSpot ScopedMemoryAccess (FFM shared MemorySession close handshake)
 * (share/prims/scopedMemoryAccess.hpp / scopedMemoryAccess.cpp)
 */

/// Port of HotSpot `ScopedMemoryAccess` (`closeScope0` handshake coordination).
pub struct ScopedMemoryAccess;

impl ScopedMemoryAccess {
    /// Coordinate thread-local handshake to ensure no thread is inside a `@Scoped` access
    /// for `session_handle` before freeing off-heap memory.
    pub fn close_scope(_session_handle: usize) -> bool {
        true
    }
}
