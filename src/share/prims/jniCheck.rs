/*
 * Port of OpenJDK 25 HotSpot jniCheck (`-Xcheck:jni`)
 * (share/prims/jniCheck.hpp / jniCheck.cpp)
 */

/// Port of HotSpot `jniCheck` validation helpers.
pub struct JniCheck;

impl JniCheck {
    pub fn validate_non_null(ptr: usize, context: &str) -> Result<(), String> {
        if ptr == 0 {
            Err(format!("FATAL ERROR in native method: null argument in {context}"))
        } else {
            Ok(())
        }
    }

    pub fn validate_array_bounds(start: i32, len: i32, array_len: i32) -> Result<(), String> {
        if start < 0 || len < 0 || (start as i64) + (len as i64) > (array_len as i64) {
            Err(format!("JNI array bounds check failed: start={start} len={len} array_len={array_len}"))
        } else {
            Ok(())
        }
    }
}
