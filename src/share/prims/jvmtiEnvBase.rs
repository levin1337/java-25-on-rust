/*
 * Port of OpenJDK 25 HotSpot JvmtiEnvBase
 * (share/prims/jvmtiEnvBase.hpp / jvmtiEnvBase.cpp)
 */

/// JVMTI execution phase (`jvmtiPhase`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum JvmtiPhase {
    OnLoad = 1,
    Primordial = 2,
    Start = 6,
    Live = 4,
    Dead = 8,
}

/// Base class for JVMTI environment implementations (`JvmtiEnvBase`).
pub struct JvmtiEnvBase;

impl JvmtiEnvBase {
    pub fn get_phase() -> JvmtiPhase {
        JvmtiPhase::Live
    }
}
