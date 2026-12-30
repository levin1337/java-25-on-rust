/*
 * Port of OpenJDK 25 HotSpot StackWatermarkKind (share/runtime/stackWatermarkKind.hpp)
 *
 * Identifies the subsystem owning a `StackWatermark` barrier on a `JavaThread`.
 */

/// HotSpot `StackWatermarkKind` enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StackWatermarkKind {
    /// Concurrent garbage collector stack watermark (ZGC / Shenandoah / G1).
    Gc = 0,
}
