/*
 * Port of OpenJDK 25 HotSpot utilities/intpow
 * (share/utilities/intpow.hpp)
 */

/// Integer exponentiation (`intpow`).
#[inline]
pub const fn intpow_u64(mut base: u64, mut exp: u32) -> u64 {
    let mut result = 1u64;
    while exp > 0 {
        if (exp & 1) != 0 {
            result = result.wrapping_mul(base);
        }
        base = base.wrapping_mul(base);
        exp >>= 1;
    }
    result
}
