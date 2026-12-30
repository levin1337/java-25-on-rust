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
}
