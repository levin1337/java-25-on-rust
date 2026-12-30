/*
 * Port of OpenJDK 25 HotSpot utilities/unsigned5
 * (share/utilities/unsigned5.hpp)
 *
 * Bit-exact port of HotSpot's UNSIGNED5 variable-length 1..5-byte integer encoding.
 */

/// Port of HotSpot `UNSIGNED5` codec (`lg_H = 6`, `H = 64`, `X = 1`, `L = 191`).
pub struct Unsigned5;

impl Unsigned5 {
    pub const LG_H: u32 = 6;
    pub const H: u32 = 1 << Self::LG_H; // 64
    pub const X: u32 = 1;               // excluded byte '\0'
    pub const L: u32 = 256 - Self::X - Self::H; // 191
    pub const MAX_LENGTH: usize = 5;

    /// Bit-exact port of `UNSIGNED5::write_uint`.
    pub fn write_uint(value: u32, out: &mut Vec<u8>) {
        if value < Self::L {
            out.push((Self::X + value) as u8);
            return;
        }
        let mut sum = value;
        for i in 0..Self::MAX_LENGTH {
            if sum < Self::L || i == Self::MAX_LENGTH - 1 {
                out.push((Self::X + sum) as u8);
                return;
            }
            sum -= Self::L;
            let b_i = Self::X + Self::L + (sum % Self::H);
            out.push(b_i as u8);
            sum >>= Self::LG_H;
        }
    }

    /// Bit-exact port of `UNSIGNED5::read_uint`.
    pub fn read_uint(buf: &[u8], pos: &mut usize) -> Option<u32> {
        let b_0 = *buf.get(*pos)? as u32;
        if b_0 < Self::X {
            return None;
        }
        let mut sum = b_0 - Self::X;
        if sum < Self::L {
            *pos += 1;
            return Some(sum);
        }
        let mut lg_h_i = Self::LG_H;
        for i in 1..Self::MAX_LENGTH {
            let b_i = *buf.get(*pos + i)? as u32;
            if b_i < Self::X {
                return None;
            }
            sum = sum.wrapping_add((b_i - Self::X).wrapping_shl(lg_h_i));
            if b_i < Self::X + Self::L || i == Self::MAX_LENGTH - 1 {
                *pos += i + 1;
                return Some(sum);
            }
            lg_h_i += Self::LG_H;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsigned5_small_and_medium_roundtrip() {
        let mut buf = Vec::new();
        for &v in &[0u32, 1, 190, 191, 192, 500, 12345, 1_000_000, u32::MAX] {
            buf.clear();
            Unsigned5::write_uint(v, &mut buf);
            assert!(buf.iter().all(|&b| b != 0), "null byte in encoding for v={v}");
            assert!(buf.len() <= Unsigned5::MAX_LENGTH);
            let mut pos = 0;
            assert_eq!(Unsigned5::read_uint(&buf, &mut pos), Some(v), "failed for v={v}");
            assert_eq!(pos, buf.len());
        }
    }
}
