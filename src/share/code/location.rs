/*
 * Port of OpenJDK 25 HotSpot Location
 * (share/code/location.hpp / location.cpp)
 *
 * Compact 32-bit bitfield describing where a compiled-frame value lives
 * (register vs stack slot, oop / narrowoop / int / lng / float / dbl / vector).
 */

use super::vmreg::VMReg;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum LocationWhere {
    OnStack = 0,
    InRegister = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum LocationType {
    Invalid = 0,
    Normal = 1,
    Oop = 2,
    IntInLong = 3,
    Lng = 4,
    FloatInDbl = 5,
    Dbl = 6,
    Addr = 7,
    NarrowOop = 8,
    Vector = 9,
}

/// Bit-packed 32-bit debug info location (`Location`).
/// Layout matches HotSpot 25:
/// - bit 0: `Where` (1 bit)
/// - bits 1..=4: `Type` (4 bits)
/// - bits 5..=31: `offset` (27 bits: stack offset in 32-bit words, or VMReg number)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Location(u32);

impl Location {
    const WHERE_MASK: u32 = 0x1;
    const TYPE_SHIFT: u32 = 1;
    const TYPE_MASK: u32 = 0xF;
    const OFFSET_SHIFT: u32 = 5;

    #[inline]
    pub const fn new_raw(raw: u32) -> Self {
        Self(raw)
    }

    #[inline]
    pub const fn new(where_: LocationWhere, ty: LocationType, offset: u32) -> Self {
        Self((where_ as u32) | ((ty as u32) << Self::TYPE_SHIFT) | (offset << Self::OFFSET_SHIFT))
    }

    #[inline]
    pub const fn new_reg_loc(ty: LocationType, reg: VMReg) -> Self {
        Self::new(LocationWhere::InRegister, ty, reg.value() as u32)
    }

    #[inline]
    pub const fn new_stk_loc(ty: LocationType, stack_offset_bytes: u32) -> Self {
        Self::new(LocationWhere::OnStack, ty, stack_offset_bytes >> 2)
    }

    #[inline]
    pub const fn raw_value(self) -> u32 {
        self.0
    }

    #[inline]
    pub const fn where_is(self) -> LocationWhere {
        if (self.0 & Self::WHERE_MASK) == 0 {
            LocationWhere::OnStack
        } else {
            LocationWhere::InRegister
        }
    }

    #[inline]
    pub const fn loc_type(self) -> LocationType {
        match (self.0 >> Self::TYPE_SHIFT) & Self::TYPE_MASK {
            1 => LocationType::Normal,
            2 => LocationType::Oop,
            3 => LocationType::IntInLong,
            4 => LocationType::Lng,
            5 => LocationType::FloatInDbl,
            6 => LocationType::Dbl,
            7 => LocationType::Addr,
            8 => LocationType::NarrowOop,
            9 => LocationType::Vector,
            _ => LocationType::Invalid,
        }
    }

    #[inline]
    pub const fn offset(self) -> u32 {
        self.0 >> Self::OFFSET_SHIFT
    }

    #[inline]
    pub const fn is_register(self) -> bool {
        matches!(self.where_is(), LocationWhere::InRegister)
    }

    #[inline]
    pub const fn is_stack(self) -> bool {
        matches!(self.where_is(), LocationWhere::OnStack)
    }

    #[inline]
    pub const fn stack_offset(self) -> u32 {
        self.offset() << 2
    }

    #[inline]
    pub const fn reg(self) -> VMReg {
        VMReg::from_reg(self.offset() as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_pack_and_unpack() {
        let stk = Location::new_stk_loc(LocationType::Oop, 24);
        assert!(stk.is_stack());
        assert_eq!(stk.loc_type(), LocationType::Oop);
        assert_eq!(stk.stack_offset(), 24);

        let reg = Location::new_reg_loc(LocationType::Normal, VMReg::from_reg(12));
        assert!(reg.is_register());
        assert_eq!(reg.loc_type(), LocationType::Normal);
        assert_eq!(reg.reg(), VMReg::from_reg(12));
    }
}
