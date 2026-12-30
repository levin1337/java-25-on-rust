/*
 * Port of OpenJDK 25 HotSpot c1_Decorators
 * (share/c1/c1_Decorators.hpp)
 */

use crate::share::oops::accessDecorators::DecoratorSet;

/// C1-specific Access API decorator bits (`c1_Decorators.hpp`).
pub const C1_NEEDS_PATCHING: DecoratorSet = 1u64 << 40;
pub const C1_MASK_BOOLEAN: DecoratorSet = 1u64 << 41;
pub const C1_WRITE_ACCESS: DecoratorSet = 1u64 << 42;
pub const C1_READ_ACCESS: DecoratorSet = 1u64 << 43;
