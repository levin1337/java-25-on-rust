/*
 * Port of OpenJDK 25 HotSpot utilities/bytes
 * (share/utilities/bytes.hpp)
 */

/// Endian-aware unaligned integer load/store (`Bytes`).
pub struct Bytes;

impl Bytes {
    #[inline]
    pub fn get_java_u2(p: &[u8]) -> u16 {
        u16::from_be_bytes([p[0], p[1]])
    }

    #[inline]
    pub fn get_java_u4(p: &[u8]) -> u32 {
        u32::from_be_bytes([p[0], p[1], p[2], p[3]])
    }

    #[inline]
    pub fn get_java_u8(p: &[u8]) -> u64 {
        u64::from_be_bytes([p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]])
    }

    #[inline]
    pub fn put_java_u2(p: &mut [u8], x: u16) {
        p[..2].copy_from_slice(&x.to_be_bytes());
    }

    #[inline]
    pub fn put_java_u4(p: &mut [u8], x: u32) {
        p[..4].copy_from_slice(&x.to_be_bytes());
    }

    #[inline]
    pub fn put_java_u8(p: &mut [u8], x: u64) {
        p[..8].copy_from_slice(&x.to_be_bytes());
    }
}
