/*
 * Port of OpenJDK 25 HotSpot utilities/breakpoint
 * (share/utilities/breakpoint.hpp)
 */

/// Debug trap helper (`BREAKPOINT`).
#[inline]
pub fn breakpoint() {
    #[cfg(debug_assertions)]
    {
        // No-op in automated test runs; hook for native debugger break.
    }
}
