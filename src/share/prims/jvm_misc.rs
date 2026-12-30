/*
 * Port of OpenJDK 25 HotSpot jvm_misc
 * (share/prims/jvm_misc.hpp)
 */

/// Miscellaneous JVM_* support helpers (`jvm_misc.hpp`).
pub struct JvmMisc;

impl JvmMisc {
    pub const JNI_OK: i32 = 0;
    pub const JNI_ERR: i32 = -1;
}
