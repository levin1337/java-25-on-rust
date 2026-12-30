/*
 * Port of OpenJDK 25 HotSpot VMReg / VMRegImpl / VMRegPair
 * (share/code/vmreg.hpp / vmreg.cpp)
 */

/// Virtual machine register identifier (`VMReg`), unifying physical registers and stack slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VMReg(pub i32);

impl VMReg {
    pub const BAD_VALUE: i32 = -1;
    pub const STACK0: i32 = 256;

    #[inline]
    pub const fn bad() -> Self {
        Self(Self::BAD_VALUE)
    }

    #[inline]
    pub const fn from_reg(reg_idx: i32) -> Self {
        Self(reg_idx)
    }

    #[inline]
    pub const fn stack2reg(offset: i32) -> Self {
        Self(Self::STACK0 + offset)
    }

    #[inline]
    pub const fn value(self) -> i32 {
        self.0
    }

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
    pub const fn reg2stack(self) -> i32 {
        self.0 - Self::STACK0
    }

    #[inline]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }

    #[inline]
    pub const fn next_n(self, n: i32) -> Self {
        Self(self.0 + n)
    }
}

/// Pair of `VMReg` slots for 64-bit / two-word values (`VMRegPair`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VMRegPair {
    second: VMReg,
    first: VMReg,
}

impl Default for VMRegPair {
    fn default() -> Self {
        Self::new()
    }
}

impl VMRegPair {
    pub const fn new() -> Self {
        Self {
            second: VMReg::bad(),
            first: VMReg::bad(),
        }
    }

    pub const fn from_pair(first: VMReg, second: VMReg) -> Self {
        Self { second, first }
    }

    #[inline]
    pub const fn first(&self) -> VMReg {
        self.first
    }

    #[inline]
    pub const fn second(&self) -> VMReg {
        self.second
    }

    #[inline]
    pub fn set1(&mut self, v: VMReg) {
        self.first = v;
        self.second = VMReg::bad();
    }

    #[inline]
    pub fn set2(&mut self, v: VMReg) {
        self.first = v;
        self.second = v.next();
    }

    #[inline]
    pub fn set_pair(&mut self, second: VMReg, first: VMReg) {
        self.second = second;
        self.first = first;
    }

    #[inline]
    pub fn set_ptr(&mut self, v: VMReg) {
        self.set2(v);
    }

    #[inline]
    pub const fn is_single_phys_reg(&self) -> bool {
        self.first.is_reg() && !self.second.is_valid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vmreg_stack_and_pair_roundtrip() {
        let s = VMReg::stack2reg(4);
        assert!(s.is_stack());
        assert!(!s.is_reg());
        assert_eq!(s.reg2stack(), 4);

        let mut p = VMRegPair::new();
        p.set2(VMReg::from_reg(6));
        assert_eq!(p.first(), VMReg::from_reg(6));
        assert_eq!(p.second(), VMReg::from_reg(7));
    }
}
