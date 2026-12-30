/*
 * Port of OpenJDK 25 HotSpot gc/z/zDriverPort
 * (share/gc/z/zDriverPort.hpp / zDriverPort.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zDriverPort.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZDriverPort;

impl ZDriverPort {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zDriverPort";
}