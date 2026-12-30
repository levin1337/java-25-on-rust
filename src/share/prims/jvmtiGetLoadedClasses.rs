/*
 * Port of OpenJDK 25 HotSpot JvmtiGetLoadedClasses
 * (share/prims/jvmtiGetLoadedClasses.hpp / jvmtiGetLoadedClasses.cpp)
 */

/// Port of HotSpot `JvmtiGetLoadedClasses`.
pub struct JvmtiGetLoadedClasses;

impl JvmtiGetLoadedClasses {
    pub fn get_loaded_classes_count(loaded: &[String]) -> usize {
        loaded.len()
    }
}
