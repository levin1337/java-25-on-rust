/*
 * Port of OpenJDK 25 HotSpot JvmtiRedefineClasses (`VM_RedefineClasses`)
 * (share/prims/jvmtiRedefineClasses.hpp / jvmtiRedefineClasses.cpp)
 */

/// Single class redefinition request (`jvmtiClassDefinition`).
#[derive(Clone, Debug)]
pub struct JvmtiClassDefinition {
    pub class_name: String,
    pub class_bytes: Vec<u8>,
}

/// Port of HotSpot `VM_RedefineClasses`.
#[derive(Clone, Debug)]
pub struct VMRedefineClasses {
    pub definitions: Vec<JvmtiClassDefinition>,
    pub load_kind: &'static str,
}

impl VMRedefineClasses {
    pub fn new(definitions: Vec<JvmtiClassDefinition>) -> Self {
        Self {
            definitions,
            load_kind: "redefine",
        }
    }
}
