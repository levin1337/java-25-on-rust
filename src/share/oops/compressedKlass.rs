/*
 * Port of OpenJDK 25 HotSpot CompressedKlassPointers
 * (share/oops/compressedKlass.hpp, compressedKlass.inline.hpp, compressedKlass.cpp)
 *
 * Implements NarrowKlass (22-bit under compact object headers, 32-bit otherwise)
 * encoding/decoding with base + shift, range/alignment checks, and protection zone.
 */

use crate::share::utilities::globalDefinitions::BYTES_PER_WORD;

/// Compressed class pointer (`typedef juint narrowKlass`).
pub type NarrowKlass = u32;

/// Compressed class pointer encoding geometry and codec (`CompressedKlassPointers`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompressedKlassPointers {
    narrow_klass_pointer_bits: u32,
    max_shift: u32,
    base: u64,
    shift: u32,
    klass_range_start: u64,
    klass_range_end: u64,
    lowest_valid_narrow_klass_id: NarrowKlass,
    highest_valid_narrow_klass_id: NarrowKlass,
    protection_zone_size: usize,
}

impl CompressedKlassPointers {
    pub const NARROW_KLASS_POINTER_BITS_NONCOH: u32 = 32;
    pub const NARROW_KLASS_POINTER_BITS_COH: u32 = 22;
    pub const MAX_SHIFT_NONCOH: u32 = 3;
    pub const MAX_SHIFT_COH: u32 = 10;

    /// `pre_initialize(use_compact_object_headers)`: configures narrow klass bit width and max shift.
    pub fn pre_initialize(use_compact_object_headers: bool) -> Self {
        let (bits, max_shift) = if use_compact_object_headers {
            (Self::NARROW_KLASS_POINTER_BITS_COH, Self::MAX_SHIFT_COH)
        } else {
            (
                Self::NARROW_KLASS_POINTER_BITS_NONCOH,
                Self::MAX_SHIFT_NONCOH,
            )
        };
        Self {
            narrow_klass_pointer_bits: bits,
            max_shift,
            base: 0,
            shift: 0,
            klass_range_start: 0,
            klass_range_end: 0,
            lowest_valid_narrow_klass_id: 0,
            highest_valid_narrow_klass_id: 0,
            protection_zone_size: 0,
        }
    }

    /// Initializes the encoding scheme for `[addr, addr + len)` with a caller-specified base and shift
    /// (`initialize_for_given_encoding` in HotSpot 25).
    pub fn initialize_for_given_encoding(
        &mut self,
        addr: u64,
        len: u64,
        requested_base: u64,
        requested_shift: u32,
    ) {
        assert!(
            requested_shift <= self.max_shift,
            "requested_shift ({requested_shift}) exceeds max_shift ({})",
            self.max_shift
        );
        self.base = requested_base;
        self.shift = requested_shift;
        self.klass_range_start = addr;
        self.klass_range_end = addr.saturating_add(len);
        self.calc_lowest_highest_narrow_klass_id();
    }

    /// Chooses an optimal base and shift for `[addr, addr + len)` (`initialize` in HotSpot 25):
    /// prefers unscaled (base=0, shift=0), then zero-based (base=0, shift=3), then base=addr.
    pub fn initialize(&mut self, addr: u64, len: u64) {
        let end = addr.saturating_add(len);
        let unscaled_limit = 1u64 << self.narrow_klass_pointer_bits;
        let zerobased_limit = 1u64 << (self.narrow_klass_pointer_bits + self.max_shift.min(3));

        let (base, shift) = if end <= unscaled_limit {
            (0, 0)
        } else if end <= zerobased_limit {
            (0, self.max_shift.min(3))
        } else {
            let align_shift = if self.narrow_klass_pointer_bits == Self::NARROW_KLASS_POINTER_BITS_COH
            {
                self.max_shift.min(3)
            } else {
                0
            };
            (addr & !((1u64 << align_shift) - 1), align_shift)
        };

        self.initialize_for_given_encoding(addr, len, base, shift);
    }

    fn calc_lowest_highest_narrow_klass_id(&mut self) {
        let lowest = (self.klass_range_start.wrapping_sub(self.base)) >> self.shift;
        let highest = (self
            .klass_range_end
            .saturating_sub(1)
            .wrapping_sub(self.base))
            >> self.shift;
        self.lowest_valid_narrow_klass_id = lowest.max(1) as NarrowKlass;
        self.highest_valid_narrow_klass_id = highest as NarrowKlass;
    }

    #[inline]
    pub const fn narrow_klass_pointer_bits(&self) -> u32 {
        self.narrow_klass_pointer_bits
    }

    #[inline]
    pub const fn max_shift(&self) -> u32 {
        self.max_shift
    }

    #[inline]
    pub const fn max_encoding_range_size(&self) -> u64 {
        1u64 << (self.narrow_klass_pointer_bits + self.max_shift)
    }

    #[inline]
    pub const fn base(&self) -> u64 {
        self.base
    }

    #[inline]
    pub const fn shift(&self) -> u32 {
        self.shift
    }

    #[inline]
    pub const fn klass_range_start(&self) -> u64 {
        self.klass_range_start
    }

    #[inline]
    pub const fn klass_range_end(&self) -> u64 {
        self.klass_range_end
    }

    #[inline]
    pub const fn encoding_range_end(&self) -> u64 {
        self.base
            .wrapping_add(1u64 << (self.narrow_klass_pointer_bits + self.shift))
    }

    #[inline]
    pub fn klass_alignment_in_bytes(&self) -> u64 {
        1u64 << self.shift.max(3)
    }

    #[inline]
    pub fn klass_alignment_in_words(&self) -> usize {
        (self.klass_alignment_in_bytes() as usize) / BYTES_PER_WORD
    }

    #[inline]
    pub const fn lowest_valid_narrow_klass_id(&self) -> NarrowKlass {
        self.lowest_valid_narrow_klass_id
    }

    #[inline]
    pub const fn highest_valid_narrow_klass_id(&self) -> NarrowKlass {
        self.highest_valid_narrow_klass_id
    }

    #[inline]
    pub const fn is_null_narrow(v: NarrowKlass) -> bool {
        v == 0
    }

    #[inline]
    pub const fn is_null_ptr(addr: usize) -> bool {
        addr == 0
    }

    #[inline]
    pub fn is_encodable(&self, addr: u64) -> bool {
        addr >= self.klass_range_start
            && addr < self.klass_range_end
            && (addr & (self.klass_alignment_in_bytes() - 1)) == 0
    }

    #[inline]
    pub fn is_valid_narrow_klass_id(&self, nk: NarrowKlass) -> bool {
        nk != 0
            && nk >= self.lowest_valid_narrow_klass_id
            && nk <= self.highest_valid_narrow_klass_id
    }

    #[inline]
    pub fn decode_not_null_without_asserts(&self, v: NarrowKlass) -> usize {
        (self.base.wrapping_add((v as u64) << self.shift)) as usize
    }

    #[inline]
    pub fn decode_without_asserts(&self, v: NarrowKlass) -> Option<usize> {
        if Self::is_null_narrow(v) {
            None
        } else {
            Some(self.decode_not_null_without_asserts(v))
        }
    }

    #[inline]
    pub fn decode_not_null(&self, v: NarrowKlass) -> usize {
        debug_assert!(!Self::is_null_narrow(v), "narrow klass value can never be zero");
        debug_assert!(
            self.is_valid_narrow_klass_id(v),
            "narrowKlass ID out of range ({v})"
        );
        self.decode_not_null_without_asserts(v)
    }

    #[inline]
    pub fn decode(&self, v: NarrowKlass) -> Option<usize> {
        if Self::is_null_narrow(v) {
            None
        } else {
            Some(self.decode_not_null(v))
        }
    }

    #[inline]
    pub fn encode_not_null_without_asserts(&self, klass_addr: usize) -> NarrowKlass {
        ((klass_addr as u64).wrapping_sub(self.base) >> self.shift) as NarrowKlass
    }

    #[inline]
    pub fn encode_not_null(&self, klass_addr: usize) -> NarrowKlass {
        debug_assert!(!Self::is_null_ptr(klass_addr), "klass value can never be zero");
        debug_assert!(
            self.is_encodable(klass_addr as u64),
            "Address {klass_addr:#x} is not encodable"
        );
        let nk = self.encode_not_null_without_asserts(klass_addr);
        debug_assert_eq!(self.decode_not_null_without_asserts(nk), klass_addr);
        debug_assert!(self.is_valid_narrow_klass_id(nk));
        nk
    }

    #[inline]
    pub fn encode(&self, klass_addr: usize) -> Option<NarrowKlass> {
        if Self::is_null_ptr(klass_addr) {
            return Some(0);
        }
        if !self.is_encodable(klass_addr as u64) {
            return None;
        }
        Some(self.encode_not_null(klass_addr))
    }

    /// Registers a guard protection zone at the start of the encoding range.
    pub fn establish_protection_zone(&mut self, size: usize) {
        self.protection_zone_size = size;
    }

    #[inline]
    pub fn is_in_protection_zone(&self, addr: u64) -> bool {
        self.protection_zone_size > 0
            && addr >= self.base
            && addr < self.base.saturating_add(self.protection_zone_size as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unscaled_and_zerobased_klass_encoding() {
        // Below 4GB -> unscaled (base=0, shift=0)
        let mut ckp = CompressedKlassPointers::pre_initialize(false);
        ckp.initialize(0x4B00_0000, 0x4000_0000);
        assert_eq!(ckp.base(), 0);
        assert_eq!(ckp.shift(), 0);
        assert_eq!(ckp.klass_alignment_in_bytes(), 8);
        let addr = 0x4B00_0100usize;
        let nk = ckp.encode(addr).unwrap();
        assert_eq!(nk, 0x4B00_0100);
        assert_eq!(ckp.decode(nk), Some(addr));
        assert_eq!(ckp.decode(0), None);

        // Between 4GB and 32GB -> zero-based, shift=3
        let mut ckp2 = CompressedKlassPointers::pre_initialize(false);
        ckp2.initialize(0x7_C000_0000, 0x4000_0000);
        assert_eq!(ckp2.base(), 0);
        assert_eq!(ckp2.shift(), 3);
        let addr2 = 0x7_C000_0040usize;
        let nk2 = ckp2.encode(addr2).unwrap();
        assert_eq!(ckp2.decode(nk2), Some(addr2));
    }

    #[test]
    fn compact_object_headers_22bit_encoding() {
        let mut ckp = CompressedKlassPointers::pre_initialize(true);
        assert_eq!(ckp.narrow_klass_pointer_bits(), 22);
        assert_eq!(ckp.max_shift(), 10);
        ckp.initialize_for_given_encoding(0x8_0000_0000, 0x4000_0000, 0x8_0000_0000, 8);
        assert_eq!(ckp.klass_alignment_in_bytes(), 256);
        let addr = 0x8_0000_0300usize;
        let nk = ckp.encode(addr).unwrap();
        assert_eq!(nk, 3);
        assert_eq!(ckp.decode(nk), Some(addr));
        // Misaligned for shift=8 (256-byte alignment)
        assert!(ckp.encode(0x8_0000_0308).is_none());
    }
}
