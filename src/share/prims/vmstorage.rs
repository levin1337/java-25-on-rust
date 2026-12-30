/*
 * Port of OpenJDK 25 HotSpot VMStorage (FFM ABI register/stack location)
 * (share/prims/vmstorage.hpp)
 */

/// Storage type for FFM `VMStorage` (x86_64 Win64 / SysV ABI).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum StorageType {
    Integer = 0,
    Vector = 1,
    Stack = 2,
    Placeholder = 3,
    Invalid = -1,
}

/// Port of HotSpot `VMStorage` describing a physical register or stack slot in FFM downcalls/upcalls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VMStorage {
    pub storage_type: StorageType,
    pub segment_mask_or_size: u16,
    pub index_or_offset: u32,
}

impl VMStorage {
    pub const fn new(storage_type: StorageType, segment_mask_or_size: u16, index_or_offset: u32) -> Self {
        Self {
            storage_type,
            segment_mask_or_size,
            index_or_offset,
        }
    }

    pub const fn invalid() -> Self {
        Self::new(StorageType::Invalid, 0, 0)
    }

    pub const fn is_valid(self) -> bool {
        !matches!(self.storage_type, StorageType::Invalid)
    }

    pub const fn is_reg(self) -> bool {
        matches!(self.storage_type, StorageType::Integer | StorageType::Vector)
    }

    pub const fn is_stack(self) -> bool {
        matches!(self.storage_type, StorageType::Stack)
    }
}
