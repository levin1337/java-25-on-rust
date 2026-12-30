/*
 * Port of OpenJDK 25 HotSpot gc/shared/suspendibleThreadSet
 * (share/gc/shared/suspendibleThreadSet.hpp / suspendibleThreadSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/suspendibleThreadSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SuspendibleThreadSet;

impl SuspendibleThreadSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/suspendibleThreadSet";
}