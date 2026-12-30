/*
 * Port of OpenJDK 25 HotSpot gc/shared/workerPolicy
 * (share/gc/shared/workerPolicy.hpp / workerPolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/workerPolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkerPolicy;

impl WorkerPolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/workerPolicy";
}