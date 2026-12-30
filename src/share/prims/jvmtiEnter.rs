/*
 * Port of OpenJDK 25 HotSpot jvmtiEnter
 * (share/prims/jvmtiEnter.xsl / generated jvmtiEnter.cpp)
 */

/// JVMTI error codes (`jvmtiError`).
pub const JVMTI_ERROR_NONE: i32 = 0;
pub const JVMTI_ERROR_INVALID_THREAD: i32 = 10;
pub const JVMTI_ERROR_INVALID_OBJECT: i32 = 20;
pub const JVMTI_ERROR_INVALID_CLASS: i32 = 21;
pub const JVMTI_ERROR_NOT_AVAILABLE: i32 = 98;
pub const JVMTI_ERROR_MUST_POSSESS_CAPABILITY: i32 = 99;
pub const JVMTI_ERROR_NULL_POINTER: i32 = 100;
pub const JVMTI_ERROR_WRONG_PHASE: i32 = 112;
