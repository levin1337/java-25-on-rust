/*
 * Port of OpenJDK 25 HotSpot gc/shared/workerThread
 * (share/gc/shared/workerThread.hpp / workerThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/workerThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkerThread;

impl WorkerThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/workerThread";
}