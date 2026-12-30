/*
 * Port of OpenJDK 25 HotSpot ForeignGlobals (FFM ABI descriptor)
 * (share/prims/foreignGlobals.hpp / foreignGlobals.cpp)
 */

use super::vmstorage::VMStorage;

/// ABI calling-convention descriptor (`ABIDescriptor` in `foreignGlobals.hpp`).
#[derive(Clone, Debug)]
pub struct ABIDescriptor {
    pub input_storage: Vec<Vec<VMStorage>>,
    pub output_storage: Vec<Vec<VMStorage>>,
    pub volatile_storage: Vec<Vec<VMStorage>>,
    pub stack_alignment_bytes: i32,
    pub shadow_space_bytes: i32,
    pub scratch1: VMStorage,
    pub scratch2: VMStorage,
}

impl ABIDescriptor {
    /// Win64 x86_64 default ABI descriptor (32-byte shadow space, 16-byte stack alignment).
    pub fn win64_default() -> Self {
        Self {
            input_storage: Vec::new(),
            output_storage: Vec::new(),
            volatile_storage: Vec::new(),
            stack_alignment_bytes: 16,
            shadow_space_bytes: 32,
            scratch1: VMStorage::invalid(),
            scratch2: VMStorage::invalid(),
        }
    }
}

/// Argument shuffle recipe (`CallRegs`).
#[derive(Clone, Debug, Default)]
pub struct CallRegs {
    pub arg_regs: Vec<VMStorage>,
    pub ret_regs: Vec<VMStorage>,
}

/// Port of HotSpot `ForeignGlobals`.
pub struct ForeignGlobals;

impl ForeignGlobals {
    pub fn is_foreign_linker_supported() -> bool {
        true
    }
}
