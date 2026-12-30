/*
 * Port of OpenJDK 25 HotSpot JvmtiClassFileReconstituter
 * (share/prims/jvmtiClassFileReconstituter.hpp / jvmtiClassFileReconstituter.cpp)
 */

/// Reconstructs `.class` bytes from an in-memory `InstanceKlass` for `RetransformClasses`.
#[derive(Clone, Debug, Default)]
pub struct JvmtiClassFileReconstituter {
    class_file_bytes: Vec<u8>,
}

impl JvmtiClassFileReconstituter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write_u4(&mut self, v: u32) {
        self.class_file_bytes.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_u2(&mut self, v: u16) {
        self.class_file_bytes.extend_from_slice(&v.to_be_bytes());
    }

    pub fn class_file_bytes(&self) -> &[u8] {
        &self.class_file_bytes
    }
}
