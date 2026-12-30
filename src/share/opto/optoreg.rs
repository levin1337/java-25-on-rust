/*
 * Port of OpenJDK 25 HotSpot opto/optoreg
 * (share/opto/optoreg.hpp)
 */

/// C2 register/stack slot number (`OptoReg::Name`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OptoReg(pub i32);

impl OptoReg {
    pub const BAD: Self = Self(-1);
    pub const SPECIAL: Self = Self(-2);
    pub const STACK0: i32 = 256;

    #[inline]
    pub const fn is_valid(self) -> bool {
        self.0 >= 0
    }

    #[inline]
    pub const fn is_reg(self) -> bool {
        self.0 >= 0 && self.0 < Self::STACK0
    }

    #[inline]
    pub const fn is_stack(self) -> bool {
        self.0 >= Self::STACK0
    }

    #[inline]
    pub const fn stack2reg(slot: i32) -> Self {
        Self(Self::STACK0 + slot)
    }

    #[inline]
    pub const fn reg2stack(self) -> i32 {
        self.0 - Self::STACK0
    }
}
