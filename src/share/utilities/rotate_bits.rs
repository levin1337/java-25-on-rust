/*
 * Port of OpenJDK 25 HotSpot utilities/rotate_bits
 * (share/utilities/rotate_bits.hpp)
 */

#[inline]
pub const fn rotate_left_u32(x: u32, d: u32) -> u32 {
    x.rotate_left(d)
}

#[inline]
pub const fn rotate_right_u32(x: u32, d: u32) -> u32 {
    x.rotate_right(d)
}

#[inline]
pub const fn rotate_left_u64(x: u64, d: u32) -> u64 {
    x.rotate_left(d)
}

#[inline]
pub const fn rotate_right_u64(x: u64, d: u32) -> u64 {
    x.rotate_right(d)
}
