/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcTraceSend
 * (share/gc/shared/gcTraceSend.hpp / gcTraceSend.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcTraceSend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcTraceSend;

impl GcTraceSend {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcTraceSend";
}