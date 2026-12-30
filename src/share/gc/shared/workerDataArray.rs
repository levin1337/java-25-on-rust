/*
 * Port of OpenJDK 25 HotSpot gc/shared/workerDataArray
 * (share/gc/shared/workerDataArray.hpp / workerDataArray.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/workerDataArray.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkerDataArray;

impl WorkerDataArray {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/workerDataArray";
}