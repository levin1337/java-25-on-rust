/*
 * Port of OpenJDK 25 HotSpot JvmtiUtil
 * (share/prims/jvmtiUtil.hpp / jvmtiUtil.cpp)
 */

use super::jvmtiEnter::*;

/// Error-name and formatting helpers (`JvmtiUtil`).
pub struct JvmtiUtil;

impl JvmtiUtil {
    pub fn error_name(err: i32) -> &'static str {
        match err {
            JVMTI_ERROR_NONE => "JVMTI_ERROR_NONE",
            JVMTI_ERROR_INVALID_THREAD => "JVMTI_ERROR_INVALID_THREAD",
            JVMTI_ERROR_INVALID_OBJECT => "JVMTI_ERROR_INVALID_OBJECT",
            JVMTI_ERROR_INVALID_CLASS => "JVMTI_ERROR_INVALID_CLASS",
            JVMTI_ERROR_NOT_AVAILABLE => "JVMTI_ERROR_NOT_AVAILABLE",
            JVMTI_ERROR_MUST_POSSESS_CAPABILITY => "JVMTI_ERROR_MUST_POSSESS_CAPABILITY",
            JVMTI_ERROR_NULL_POINTER => "JVMTI_ERROR_NULL_POINTER",
            JVMTI_ERROR_WRONG_PHASE => "JVMTI_ERROR_WRONG_PHASE",
            _ => "JVMTI_ERROR_UNKNOWN",
        }
    }
}
