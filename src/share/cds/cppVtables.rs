/*
 * Port of OpenJDK 25 HotSpot CppVtables
 * (share/cds/cppVtables.hpp / cppVtables.cpp)
 */

/// Metadata kind index for CDS vtable patching (`CppVtables`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum CppVtableKind {
    ConstantPool = 0,
    InstanceKlass = 1,
    InstanceClassLoaderKlass = 2,
    InstanceMirrorKlass = 3,
    InstanceRefKlass = 4,
    InstanceStackChunkKlass = 5,
    Method = 6,
    ObjArrayKlass = 7,
    TypeArrayKlass = 8,
}

pub struct CppVtables;

impl CppVtables {
    pub const NUM_KINDS: usize = 9;
}
