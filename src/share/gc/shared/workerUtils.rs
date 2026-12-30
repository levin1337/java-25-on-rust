/*
 * Port of OpenJDK 25 HotSpot gc/shared/workerUtils
 * (share/gc/shared/workerUtils.hpp / workerUtils.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/workerUtils.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkerUtils;

impl WorkerUtils {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/workerUtils";
}