/*
 * Port of OpenJDK 25 HotSpot c1_RangeCheckElimination
 * (share/c1/c1_RangeCheckElimination.hpp / c1_RangeCheckElimination.cpp)
 */

/// Linear expression `scale * var + constant` (`Bound` / `Instruction` index form).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    pub var_id: Option<usize>,
    pub constant: i32,
}

impl Bound {
    pub const fn constant(c: i32) -> Self {
        Self {
            var_id: None,
            constant: c,
        }
    }

    pub const fn var_plus(var_id: usize, offset: i32) -> Self {
        Self {
            var_id: Some(var_id),
            constant: offset,
        }
    }
}

/// Loop-level bounds range `[lower, upper]` for an induction variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundRange {
    pub lower: Bound,
    pub upper: Bound,
}

/// Port of HotSpot C1 `RangeCheckEliminator`.
pub struct RangeCheckEliminator;

impl RangeCheckEliminator {
    /// Returns `true` if `index` (ranging in `[0, length_var - 1]`) is provably within `[0, array_len)`
    /// for a counted loop `for (i = init; i < limit; i += stride)`.
    pub fn can_eliminate_check(
        init: i32,
        limit_is_array_len: bool,
        stride: i32,
        index_offset: i32,
    ) -> bool {
        if stride <= 0 || !limit_is_array_len {
            return false;
        }
        // 0 <= init + index_offset and i + index_offset < array_len (for index_offset <= 0)
        init.checked_add(index_offset).is_some_and(|v| v >= 0) && index_offset <= 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rce_proves_standard_counted_loop_safe() {
        assert!(RangeCheckEliminator::can_eliminate_check(0, true, 1, 0));
        assert!(!RangeCheckEliminator::can_eliminate_check(0, true, 1, 1));
        assert!(!RangeCheckEliminator::can_eliminate_check(-1, true, 1, 0));
    }
}
