/*
 * Port of OpenJDK 25 HotSpot gc/shared/classUnloadingContext
 * (share/gc/shared/classUnloadingContext.hpp / classUnloadingContext.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/classUnloadingContext.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClassUnloadingContext;

impl ClassUnloadingContext {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/classUnloadingContext";
}