/*
 * Port of OpenJDK 25 HotSpot forte (AsyncGetCallTrace profiler support)
 * (share/prims/forte.hpp / forte.cpp)
 */

/// AsyncGetCallTrace frame descriptor (`ASGCT_CallFrame`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AsgctCallFrame {
    pub lineno: i32,
    pub method_id: usize,
}

/// AsyncGetCallTrace result buffer (`ASGCT_CallTrace`).
#[derive(Clone, Debug, Default)]
pub struct AsgctCallTrace {
    pub num_frames: i32,
    pub frames: Vec<AsgctCallFrame>,
}

/// Port of HotSpot `Forte`.
pub struct Forte;

impl Forte {
    pub const TICKS_NO_JAVA_FRAME: i32 = 0;
    pub const TICKS_NO_CLASS_LOAD: i32 = -1;
    pub const TICKS_GC_ACTIVE: i32 = -2;
    pub const TICKS_UNKNOWN_NOT_JAVA: i32 = -3;
    pub const TICKS_NOT_WALKABLE_NOT_JAVA: i32 = -4;
    pub const TICKS_UNKNOWN_JAVA: i32 = -5;
    pub const TICKS_NOT_WALKABLE_JAVA: i32 = -6;
}
