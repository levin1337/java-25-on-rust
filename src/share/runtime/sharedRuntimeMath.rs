/*
 * Port of OpenJDK 25 HotSpot SharedRuntimeMath (share/runtime/sharedRuntimeMath.hpp)
 *
 * Low-level IEEE-754 double-precision bit manipulation helpers (`high`, `low`,
 * `set_high`, `set_low`, `copysign_a`, `scalbn_a`) used by HotSpot's fdlibm
 * transcendental intrinsics (`sharedRuntimeTrig.rs`, `sharedRuntimeTrans.rs`).
 */

/// Split IEEE-754 double into high/low 32-bit signed words (matching HotSpot `DoubleIntConv`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoubleIntConv {
    pub hi: i32,
    pub lo: i32,
}

impl DoubleIntConv {
    #[inline]
    pub const fn from_f64(d: f64) -> Self {
        let bits = d.to_bits();
        Self {
            hi: (bits >> 32) as i32,
            lo: bits as i32,
        }
    }

    #[inline]
    pub const fn to_f64(self) -> f64 {
        let bits = ((self.hi as u32 as u64) << 32) | (self.lo as u32 as u64);
        f64::from_bits(bits)
    }
}

/// Returns the high 32 bits of an IEEE-754 `f64` as `i32` (`__HI`).
#[inline]
pub const fn high(d: f64) -> i32 {
    (d.to_bits() >> 32) as i32
}

/// Returns the low 32 bits of an IEEE-754 `f64` as `i32` (`__LO`).
#[inline]
pub const fn low(d: f64) -> i32 {
    d.to_bits() as i32
}

/// Replaces the high 32 bits of `*d` (`set_high`).
#[inline]
pub fn set_high(d: &mut f64, hi: i32) {
    let lo = d.to_bits() & 0x0000_0000_FFFF_FFFF;
    *d = f64::from_bits(((hi as u32 as u64) << 32) | lo);
}

/// Replaces the low 32 bits of `*d` (`set_low`).
#[inline]
pub fn set_low(d: &mut f64, lo: i32) {
    let hi = d.to_bits() & 0xFFFF_FFFF_0000_0000;
    *d = f64::from_bits(hi | (lo as u32 as u64));
}

/// Constructs an `f64` from high and low 32-bit signed words.
#[inline]
pub const fn from_hi_lo(hi: i32, lo: i32) -> f64 {
    DoubleIntConv { hi, lo }.to_f64()
}

/// HotSpot `copysignA(x, y)`: returns a value with the magnitude of `x` and sign of `y`.
#[inline]
pub const fn copysign_a(x: f64, y: f64) -> f64 {
    let hx = (high(x) & 0x7fff_ffff) | (high(y) & (0x8000_0000u32 as i32));
    from_hi_lo(hx, low(x))
}

const TWO54: f64 = 1.80143985094819840000e+16; // 0x43500000, 0x00000000
const TWOM54: f64 = 5.55111512312578270212e-17; // 0x3C900000, 0x00000000
const HUGE_X: f64 = 1.0e+300;
const TINY: f64 = 1.0e-300;

/// HotSpot `scalbnA(x, n)`: computes `x * 2^n` by direct IEEE-754 exponent manipulation.
pub fn scalbn_a(mut x: f64, n: i32) -> f64 {
    let mut hx = high(x);
    let lx = low(x);
    let mut k = (hx & 0x7ff0_0000) >> 20; // extract exponent
    if k == 0 {
        // 0 or subnormal x
        if (lx | (hx & 0x7fff_ffff)) == 0 {
            return x; // +-0
        }
        x *= TWO54;
        hx = high(x);
        k = ((hx & 0x7ff0_0000) >> 20) - 54;
        if n < -50000 {
            return TINY * x; // underflow
        }
    }
    if k == 0x7ff {
        return x + x; // NaN or Inf
    }
    k = k.saturating_add(n);
    if k > 0x7fe {
        return HUGE_X * copysign_a(HUGE_X, x); // overflow
    }
    if k > 0 {
        // normal result
        set_high(&mut x, (hx & (0x800f_ffffu32 as i32)) | (k << 20));
        return x;
    }
    if k <= -54 {
        if n > 50000 {
            // in case integer overflow in n+k
            return HUGE_X * copysign_a(HUGE_X, x);
        } else {
            return TINY * copysign_a(TINY, x); // underflow
        }
    }
    k += 54; // subnormal result
    set_high(&mut x, (hx & (0x800f_ffffu32 as i32)) | (k << 20));
    x * TWOM54
}

/// Returns `|x|` with sign bit cleared.
#[inline]
pub const fn fabs_bits(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & 0x7fff_ffff_ffff_ffff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hi_lo_roundtrip() {
        let x = -3.141592653589793_f64;
        let hi = high(x);
        let lo = low(x);
        assert_eq!(from_hi_lo(hi, lo).to_bits(), x.to_bits());

        let mut y = 1.0_f64;
        set_high(&mut y, hi);
        set_low(&mut y, lo);
        assert_eq!(y.to_bits(), x.to_bits());
    }

    #[test]
    fn test_copysign_and_scalbn() {
        assert_eq!(copysign_a(2.5, -1.0), -2.5);
        assert_eq!(copysign_a(-2.5, 0.0), 2.5);
        assert_eq!(scalbn_a(1.5, 3), 12.0);
        assert_eq!(scalbn_a(1.0, -1022), f64::MIN_POSITIVE);
        assert_eq!(scalbn_a(1.0, -1074), f64::from_bits(1));
        assert!(scalbn_a(1.0, 2000).is_infinite());
        assert_eq!(scalbn_a(0.0, 100), 0.0);
    }
}
