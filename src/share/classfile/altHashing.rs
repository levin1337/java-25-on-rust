/*
 * Port of OpenJDK 25 HotSpot AltHashing
 * (share/classfile/altHashing.hpp / altHashing.cpp)
 *
 * Murmur3-32 and HalfSipHash-2-4 matching HotSpot's exact constants.
 */

/// Port of HotSpot `AltHashing`.
pub struct AltHashing;

impl AltHashing {
    /// Exact HotSpot `AltHashing::murmur3_32(seed, data)` over 32-bit words.
    pub fn murmur3_32_u32(seed: u32, data: &[u32]) -> u32 {
        let mut h1 = seed;
        let c1: u32 = 0xcc9e_2d51;
        let c2: u32 = 0x1b87_3593;

        for &k in data {
            let mut k1 = k.wrapping_mul(c1);
            k1 = k1.rotate_left(15);
            k1 = k1.wrapping_mul(c2);
            h1 ^= k1;
            h1 = h1.rotate_left(13);
            h1 = h1.wrapping_mul(5).wrapping_add(0xe654_6b64);
        }

        h1 ^= (data.len() as u32) * 4;
        h1 ^= h1 >> 16;
        h1 = h1.wrapping_mul(0x85eb_ca6b);
        h1 ^= h1 >> 13;
        h1 = h1.wrapping_mul(0xc2b2_ae35);
        h1 ^= h1 >> 16;
        h1
    }

    /// HotSpot `AltHashing::murmur3_32(seed, bytes)`.
    pub fn murmur3_32_bytes(seed: u32, data: &[u8]) -> u32 {
        let mut h1 = seed;
        let c1: u32 = 0xcc9e_2d51;
        let c2: u32 = 0x1b87_3593;
        let mut chunks = data.chunks_exact(4);
        for c in &mut chunks {
            let mut k1 = u32::from_le_bytes([c[0], c[1], c[2], c[3]]).wrapping_mul(c1);
            k1 = k1.rotate_left(15).wrapping_mul(c2);
            h1 ^= k1;
            h1 = h1.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
        }
        let rem = chunks.remainder();
        let mut k1 = 0u32;
        if rem.len() >= 3 {
            k1 ^= (rem[2] as u32) << 16;
        }
        if rem.len() >= 2 {
            k1 ^= (rem[1] as u32) << 8;
        }
        if !rem.is_empty() {
            k1 ^= rem[0] as u32;
            k1 = k1.wrapping_mul(c1).rotate_left(15).wrapping_mul(c2);
            h1 ^= k1;
        }
        h1 ^= data.len() as u32;
        h1 ^= h1 >> 16;
        h1 = h1.wrapping_mul(0x85eb_ca6b);
        h1 ^= h1 >> 13;
        h1 = h1.wrapping_mul(0xc2b2_ae35);
        h1 ^= h1 >> 16;
        h1
    }

    /// HotSpot `AltHashing::halfsiphash_24(seed, data)` returning a 32-bit hash.
    pub fn halfsiphash_24(seed: u64, data: &[u8]) -> u32 {
        let k0 = seed as u32;
        let k1 = (seed >> 32) as u32;
        let mut v0 = k0;
        let mut v1 = k1;
        let mut v2 = 0x6c79_6765u32 ^ k0;
        let mut v3 = 0x7465_6462u32 ^ k1;

        #[inline]
        fn sipround(v0: &mut u32, v1: &mut u32, v2: &mut u32, v3: &mut u32) {
            *v0 = v0.wrapping_add(*v1);
            *v1 = v1.rotate_left(5);
            *v1 ^= *v0;
            *v0 = v0.rotate_left(16);
            *v2 = v2.wrapping_add(*v3);
            *v3 = v3.rotate_left(8);
            *v3 ^= *v2;
            *v0 = v0.wrapping_add(*v3);
            *v3 = v3.rotate_left(7);
            *v3 ^= *v0;
            *v2 = v2.wrapping_add(*v1);
            *v1 = v1.rotate_left(13);
            *v1 ^= *v2;
            *v2 = v2.rotate_left(16);
        }

        let mut chunks = data.chunks_exact(4);
        for c in &mut chunks {
            let m = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
            v3 ^= m;
            sipround(&mut v0, &mut v1, &mut v2, &mut v3);
            sipround(&mut v0, &mut v1, &mut v2, &mut v3);
            v0 ^= m;
        }

        let mut b = ((data.len() as u32) & 0xff) << 24;
        let rem = chunks.remainder();
        for (i, &byte) in rem.iter().enumerate() {
            b |= (byte as u32) << (i * 8);
        }
        v3 ^= b;
        sipround(&mut v0, &mut v1, &mut v2, &mut v3);
        sipround(&mut v0, &mut v1, &mut v2, &mut v3);
        v0 ^= b;

        v2 ^= 0xff;
        for _ in 0..4 {
            sipround(&mut v0, &mut v1, &mut v2, &mut v3);
        }
        v1 ^ v3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alt_hashing_murmur3_and_halfsiphash_deterministic() {
        let h1 = AltHashing::murmur3_32_bytes(0, b"java/lang/Object");
        let h2 = AltHashing::murmur3_32_bytes(0, b"java/lang/Object");
        let h3 = AltHashing::murmur3_32_bytes(0, b"java/lang/String");
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);

        let s1 = AltHashing::halfsiphash_24(0x0123_4567_89ab_cdef, b"hello");
        let s2 = AltHashing::halfsiphash_24(0x0123_4567_89ab_cdef, b"world");
        assert_ne!(s1, s2);
    }
}
