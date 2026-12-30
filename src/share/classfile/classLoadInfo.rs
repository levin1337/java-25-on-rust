/*
 * Port of OpenJDK 25 HotSpot ClassLoadInfo / ClassInstanceInfo
 * (share/classfile/classLoadInfo.hpp)
 */

/// Hidden-class nest host & classData options (`ClassInstanceInfo`).
#[derive(Clone, Debug, Default)]
pub struct ClassInstanceInfo {
    pub dynamic_nest_host: Option<String>,
    pub class_data_handle: usize,
}

/// Parameters passed to `KlassFactory::create_from_stream` (`ClassLoadInfo`).
#[derive(Clone, Debug, Default)]
pub struct ClassLoadInfo {
    pub protection_domain_handle: usize,
    pub cl_inst_info: ClassInstanceInfo,
    pub is_hidden: bool,
    pub is_strong_hidden: bool,
    pub can_access_vm_annotations: bool,
}

impl ClassLoadInfo {
    pub fn new(protection_domain_handle: usize) -> Self {
        Self {
            protection_domain_handle,
            ..Self::default()
        }
    }
}
