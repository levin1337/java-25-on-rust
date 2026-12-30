/*
 * Port of OpenJDK 25 HotSpot JvmtiManageCapabilities
 * (share/prims/jvmtiManageCapabilities.hpp / jvmtiManageCapabilities.cpp)
 */

/// JVMTI capability bitflags (`jvmtiCapabilities`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JvmtiCapabilities(pub u64);

impl JvmtiCapabilities {
    pub const CAN_TAG_OBJECTS: u64 = 1 << 0;
    pub const CAN_GENERATE_FIELD_MODIFICATION_EVENTS: u64 = 1 << 1;
    pub const CAN_GENERATE_FIELD_ACCESS_EVENTS: u64 = 1 << 2;
    pub const CAN_GET_BYTECODES: u64 = 1 << 3;
    pub const CAN_GET_SYNTHETIC_ATTRIBUTE: u64 = 1 << 4;
    pub const CAN_REDEFINE_CLASSES: u64 = 1 << 5;
    pub const CAN_RETRANSFORM_CLASSES: u64 = 1 << 6;
    pub const CAN_GENERATE_SINGLE_STEP_EVENTS: u64 = 1 << 7;
    pub const CAN_GENERATE_EXCEPTION_EVENTS: u64 = 1 << 8;
    pub const CAN_GENERATE_FRAME_POP_EVENTS: u64 = 1 << 9;
    pub const CAN_GENERATE_BREAKPOINT_EVENTS: u64 = 1 << 10;
    pub const CAN_SUSPEND: u64 = 1 << 11;
    pub const CAN_ACCESS_LOCAL_VARIABLES: u64 = 1 << 12;

    pub fn has(self, cap: u64) -> bool {
        (self.0 & cap) == cap
    }

    pub fn add(&mut self, cap: u64) {
        self.0 |= cap;
    }

    pub fn relinquish(&mut self, cap: u64) {
        self.0 &= !cap;
    }
}

pub struct JvmtiManageCapabilities;

impl JvmtiManageCapabilities {
    pub fn potential_capabilities() -> JvmtiCapabilities {
        JvmtiCapabilities(
            JvmtiCapabilities::CAN_TAG_OBJECTS
                | JvmtiCapabilities::CAN_GET_BYTECODES
                | JvmtiCapabilities::CAN_REDEFINE_CLASSES
                | JvmtiCapabilities::CAN_RETRANSFORM_CLASSES
                | JvmtiCapabilities::CAN_GENERATE_SINGLE_STEP_EVENTS
                | JvmtiCapabilities::CAN_GENERATE_BREAKPOINT_EVENTS
                | JvmtiCapabilities::CAN_SUSPEND
                | JvmtiCapabilities::CAN_ACCESS_LOCAL_VARIABLES,
        )
    }
}
