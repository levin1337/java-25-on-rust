/*
 * Port of OpenJDK 25 HotSpot JNIAccessMark
 * (share/jvmci/jniAccessMark.inline.hpp)
 */

/// RAII guard for JVMCI VM-to-JNI transitions (`JNIAccessMark`).
pub struct JNIAccessMark {
    env_ptr: usize,
}

impl JNIAccessMark {
    pub fn new(env_ptr: usize) -> Self {
        Self { env_ptr }
    }

    pub fn env(&self) -> usize {
        self.env_ptr
    }
}
