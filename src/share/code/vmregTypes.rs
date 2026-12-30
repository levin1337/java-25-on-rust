/*
 * Port of OpenJDK 25 HotSpot vmregTypes
 * (share/code/vmregTypes.hpp)
 */

pub use super::vmreg::{VMReg, VMRegPair};

/// Slot size in bytes of a single `VMReg` stack unit (HotSpot `VMRegImpl::stack_slot_size = 4`).
pub const VMREG_STACK_SLOT_SIZE: usize = 4;
/// Number of `VMReg` stack slots per machine word on 64-bit platforms.
pub const VMREG_SLOTS_PER_WORD: usize = 2;
