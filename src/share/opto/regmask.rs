/*
 * Port of OpenJDK 25 HotSpot opto/regmask
 * (share/opto/regmask.hpp / regmask.cpp)
 */

use super::optoreg::OptoReg;

/// Register mask bitset used by C2 Matcher & Chaitin allocator (`RegMask`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegMask {
    bits: [u64; 8], // 512 bits covering physical regs + stack slots
    all_stack: bool,
}

impl RegMask {
    pub const fn empty() -> Self {
        Self {
            bits: [0; 8],
            all_stack: false,
        }
    }

    pub fn insert(&mut self, reg: OptoReg) {
        if reg.0 >= 0 {
            let idx = reg.0 as usize;
            if idx < 512 {
                self.bits[idx / 64] |= 1u64 << (idx % 64);
            } else {
                self.all_stack = true;
            }
        }
    }

    pub fn remove(&mut self, reg: OptoReg) {
        if reg.0 >= 0 {
            let idx = reg.0 as usize;
            if idx < 512 {
                self.bits[idx / 64] &= !(1u64 << (idx % 64));
            }
        }
    }

    pub fn member(&self, reg: OptoReg) -> bool {
        if reg.0 < 0 {
            return false;
        }
        let idx = reg.0 as usize;
        if idx < 512 {
            (self.bits[idx / 64] & (1u64 << (idx % 64))) != 0
        } else {
            self.all_stack
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.all_stack && self.bits.iter().all(|&w| w == 0)
    }

    pub fn size(&self) -> u32 {
        self.bits.iter().map(|w| w.count_ones()).sum()
    }

    pub fn find_first_elem(&self) -> OptoReg {
        for (wi, &w) in self.bits.iter().enumerate() {
            if w != 0 {
                return OptoReg((wi * 64 + w.trailing_zeros() as usize) as i32);
            }
        }
        OptoReg::BAD
    }

    pub fn and_with(&mut self, other: &Self) {
        for (a, &b) in self.bits.iter_mut().zip(other.bits.iter()) {
            *a &= b;
        }
        self.all_stack &= other.all_stack;
    }

    pub fn or_with(&mut self, other: &Self) {
        for (a, &b) in self.bits.iter_mut().zip(other.bits.iter()) {
            *a |= b;
        }
        self.all_stack |= other.all_stack;
    }

    pub fn subtract(&mut self, other: &Self) {
        for (a, &b) in self.bits.iter_mut().zip(other.bits.iter()) {
            *a &= !b;
        }
        if other.all_stack {
            self.all_stack = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reg_mask_set_operations() {
        let mut a = RegMask::empty();
        a.insert(OptoReg(3));
        a.insert(OptoReg(12));
        let mut b = RegMask::empty();
        b.insert(OptoReg(12));
        b.insert(OptoReg(15));
        a.and_with(&b);
        assert_eq!(a.size(), 1);
        assert_eq!(a.find_first_elem(), OptoReg(12));
    }
}
