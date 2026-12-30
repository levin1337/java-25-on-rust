/*
 * Port of OpenJDK 25 HotSpot JvmtiAgent
 * (share/prims/jvmtiAgent.hpp / jvmtiAgent.cpp)
 */

/// Loaded `-agentlib` / `-agentpath` / `-javaagent` descriptor (`JvmtiAgent`).
#[derive(Clone, Debug)]
pub struct JvmtiAgent {
    pub name: String,
    pub options: String,
    pub is_absolute_path: bool,
    pub is_dynamic: bool,
    pub is_instrument_lib: bool,
    pub is_loaded: bool,
}

impl JvmtiAgent {
    pub fn new(name: impl Into<String>, options: impl Into<String>, is_absolute_path: bool) -> Self {
        Self {
            name: name.into(),
            options: options.into(),
            is_absolute_path,
            is_dynamic: false,
            is_instrument_lib: false,
            is_loaded: false,
        }
    }
}
