/*
 * Port of OpenJDK 25 HotSpot utilities/reverse_bits
 * (share/utilities/reverse_bits.hpp)
 */

#[inline]
pub const fn reverse_bits_u32(x: u32) -> u32 {
    x.reverse_bits()
}

#[inline]
pub const fn reverse_bits_u64(x: u64) -> u64 {
    x.reverse_bits()
}
