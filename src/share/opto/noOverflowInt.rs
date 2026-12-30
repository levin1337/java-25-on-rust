/*
 * Port of OpenJDK 25 HotSpot opto/noOverflowInt
 * (share/opto/noOverflowInt.hpp)
 */

/// Overflow-detecting `i32` used by C2 SuperWord & MemPointer (`NoOverflowInt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoOverflowInt {
    value: i32,
    is_nan: bool,
}

impl NoOverflowInt {
    pub const fn new(value: i32) -> Self {
        Self {
            value,
            is_nan: false,
        }
    }

    pub const fn make_nan() -> Self {
        Self {
            value: 0,
            is_nan: true,
        }
    }

    pub const fn is_nan(self) -> bool {
        self.is_nan
    }

    pub const fn value(self) -> i32 {
        debug_assert!(!self.is_nan);
        self.value
    }

    pub fn add(self, other: Self) -> Self {
        if self.is_nan || other.is_nan {
            return Self::make_nan();
        }
        match self.value.checked_add(other.value) {
            Some(v) => Self::new(v),
            None => Self::make_nan(),
        }
    }

    pub fn mul(self, other: Self) -> Self {
        if self.is_nan || other.is_nan {
            return Self::make_nan();
        }
        match self.value.checked_mul(other.value) {
            Some(v) => Self::new(v),
            None => Self::make_nan(),
        }
    }
}
