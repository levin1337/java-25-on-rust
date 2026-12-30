/*
 * Port of OpenJDK 25 HotSpot JvmtiEnv
 * (share/prims/jvmtiEnv.cpp)
 */

use super::jvmtiManageCapabilities::JvmtiCapabilities;

/// JVMTI agent environment (`JvmtiEnv`).
#[derive(Clone, Debug, Default)]
pub struct JvmtiEnv {
    pub version: u32,
    pub capabilities: JvmtiCapabilities,
    pub env_local_storage: usize,
    pub is_valid: bool,
}

impl JvmtiEnv {
    pub const JVMTI_VERSION_25: u32 = 0x3019_0000;

    pub fn new(version: u32) -> Self {
        Self {
            version,
            capabilities: JvmtiCapabilities::default(),
            env_local_storage: 0,
            is_valid: true,
        }
    }

    pub fn dispose(&mut self) {
        self.is_valid = false;
    }
}
