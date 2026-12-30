/*
 * Port of OpenJDK 25 HotSpot KlassFactory
 * (share/classfile/klassFactory.hpp / klassFactory.cpp)
 */

use super::classLoadInfo::ClassLoadInfo;

/// Factory entry point for parsing and creating `InstanceKlass` from a classfile stream (`KlassFactory`).
pub struct KlassFactory;

impl KlassFactory {
    pub fn check_shared_class_file_load_hook(_class_name: &str, _info: &ClassLoadInfo) -> bool {
        false
    }
}
