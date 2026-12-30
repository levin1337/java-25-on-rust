/*
 * Port of OpenJDK 25 HotSpot JvmtiExtensions
 * (share/prims/jvmtiExtensions.hpp / jvmtiExtensions.cpp)
 */

/// HotSpot JVMTI extension function descriptor (`JvmtiExtensions`).
#[derive(Clone, Debug)]
pub struct JvmtiExtensionFunctionInfo {
    pub id: String,
    pub short_description: String,
}

pub struct JvmtiExtensions;

impl JvmtiExtensions {
    pub fn get_functions() -> Vec<JvmtiExtensionFunctionInfo> {
        vec![JvmtiExtensionFunctionInfo {
            id: "com.sun.hotspot.functions.IsClassUnloadingEnabled".into(),
            short_description: "Tell if class unloading is enabled".into(),
        }]
    }
}
