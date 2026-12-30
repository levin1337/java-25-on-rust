/*
 * Port of OpenJDK 25 HotSpot JavaThreadStatus
 * (share/classfile/javaThreadStatus.hpp)
 *
 * Exact JVMTI / java.lang.Thread.State bitmask values.
 */

/// Port of HotSpot `JavaThreadStatus` enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum JavaThreadStatus {
    New = 0,
    Runnable = 0x0001 | 0x0004,
    Sleeping = 0x0001 | 0x0080 | 0x0020 | 0x0040,
    InObjectWait = 0x0001 | 0x0080 | 0x0010 | 0x0100,
    InObjectWaitTimed = 0x0001 | 0x0080 | 0x0020 | 0x0100,
    Parked = 0x0001 | 0x0080 | 0x0010 | 0x0200,
    ParkedTimed = 0x0001 | 0x0080 | 0x0020 | 0x0200,
    BlockedOnMonitorEnter = 0x0001 | 0x0400,
    Terminated = 0x0002,
}

impl JavaThreadStatus {
    pub const fn as_jvmti_state(self) -> i32 {
        self as i32
    }
}
