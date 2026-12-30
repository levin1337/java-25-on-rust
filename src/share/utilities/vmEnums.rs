/*
 * Port of OpenJDK 25 HotSpot vmEnums
 * (share/utilities/vmEnums.hpp)
 */

/// JVM thread-state and compiler-level enums (`vmEnums.hpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum JavaThreadState {
    Uninitialized = 0,
    New = 2,
    InNative = 4,
    InNativeTrans = 5,
    InVm = 6,
    InVmTrans = 7,
    InJava = 8,
    InJavaTrans = 9,
    Blocked = 10,
    BlockedTrans = 11,
}
