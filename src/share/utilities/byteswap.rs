/*
 * Port of OpenJDK 25 HotSpot utilities/byteswap
 * (share/utilities/byteswap.hpp)
 */

#[inline]
pub const fn byteswap_u16(x: u16) -> u16 {
    x.swap_bytes()
}

#[inline]
pub const fn byteswap_u32(x: u32) -> u32 {
    x.swap_bytes()
}

#[inline]
pub const fn byteswap_u64(x: u64) -> u64 {
    x.swap_bytes()
}
