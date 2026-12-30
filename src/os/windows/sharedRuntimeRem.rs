//! Port of OpenJDK 25 HotSpot `os/windows/sharedRuntimeRem.cpp`.
//!
//! Exact IEEE-754 `__ieee754_fmod` implementation (`SharedRuntime::fmod_winx64`,
//! `drem`, and `frem`) matching HotSpot's fdlibm-derived remainder semantics
//! (avoiding historical MSVC CRT `fmod` edge-case bugs).

const ONE: f64 = 1.0;
const ZERO: [f64; 2] = [0.0, -0.0];

/// Port of `SharedRuntime` floating-point remainder functions on Windows x64.
pub struct SharedRuntime;

impl SharedRuntime {
    /// Exact 1:1 port of `SharedRuntime::fmod_winx64(double x, double y)`
    /// (`sharedRuntimeRem.cpp`, originally fdlibm `__ieee754_fmod`).
    pub fn fmod_winx64(x: f64, y: f64) -> f64 {
        let x_bits = x.to_bits();
        let y_bits = y.to_bits();

        let mut hx = (x_bits >> 32) as i32;
        let mut lx = x_bits as u32;
        let mut hy = (y_bits >> 32) as i32;
        let mut ly = y_bits as u32;

        let sx = hx & (0x8000_0000u32 as i32); // sign of x
        hx ^= sx; // |x|
        hy &= 0x7FFF_FFFF; // |y|

        // Purge off exception values: y == 0, x not finite, or y is NaN
        let ly_nz = ((ly | ly.wrapping_neg()) >> 31) as i32;
        if (hy as u32 | ly) == 0 || hx >= 0x7FF0_0000 || (hy | ly_nz) > 0x7FF0_0000 {
            return (x * y) / (x * y);
        }

        if hx <= hy {
            if hx < hy || lx < ly {
                return x; // |x| < |y| => return x
            }
            if lx == ly {
                return ZERO[((sx as u32) >> 31) as usize]; // |x| == |y| => sign(x) * 0.0
            }
        }

        // Determine ix = ilogb(x)
        let mut ix: i32;
        if hx < 0x0010_0000 {
            // subnormal x
            if hx == 0 {
                ix = -1043;
                let mut i = lx as i32;
                while i > 0 {
                    i <<= 1;
                    ix -= 1;
                }
            } else {
                ix = -1022;
                let mut i = hx << 11;
                while i > 0 {
                    i <<= 1;
                    ix -= 1;
                }
            }
        } else {
            ix = (hx >> 20) - 1023;
        }

        // Determine iy = ilogb(y)
        let mut iy: i32;
        if hy < 0x0010_0000 {
            // subnormal y
            if hy == 0 {
                iy = -1043;
                let mut i = ly as i32;
                while i > 0 {
                    i <<= 1;
                    iy -= 1;
                }
            } else {
                iy = -1022;
                let mut i = hy << 11;
                while i > 0 {
                    i <<= 1;
                    iy -= 1;
                }
            }
        } else {
            iy = (hy >> 20) - 1023;
        }

        // Set up {hx, lx}, {hy, ly} and align y to x
        if ix >= -1022 {
            hx = 0x0010_0000 | (0x000F_FFFF & hx);
        } else {
            let n = -1022 - ix;
            if n <= 31 {
                hx = (hx << n) | ((lx >> (32 - n)) as i32);
                lx <<= n;
            } else {
                hx = (lx << (n - 32)) as i32;
                lx = 0;
            }
        }
        if iy >= -1022 {
            hy = 0x0010_0000 | (0x000F_FFFF & hy);
        } else {
            let n = -1022 - iy;
            if n <= 31 {
                hy = (hy << n) | ((ly >> (32 - n)) as i32);
                ly <<= n;
            } else {
                hy = (ly << (n - 32)) as i32;
                ly = 0;
            }
        }

        // Fixed-point fmod loop
        let mut n = ix - iy;
        while n != 0 {
            n -= 1;
            let mut hz = hx - hy;
            let lz = lx.wrapping_sub(ly);
            if lx < ly {
                hz -= 1;
            }
            if hz < 0 {
                hx = hx + hx + ((lx >> 31) as i32);
                lx = lx.wrapping_add(lx);
            } else {
                if ((hz as u32) | lz) == 0 {
                    return ZERO[((sx as u32) >> 31) as usize];
                }
                hx = hz + hz + ((lz >> 31) as i32);
                lx = lz.wrapping_add(lz);
            }
        }

        let mut hz = hx - hy;
        let lz = lx.wrapping_sub(ly);
        if lx < ly {
            hz -= 1;
        }
        if hz >= 0 {
            hx = hz;
            lx = lz;
        }

        // Convert back to floating-point and restore sign
        if ((hx as u32) | lx) == 0 {
            return ZERO[((sx as u32) >> 31) as usize];
        }
        while hx < 0x0010_0000 {
            hx = hx + hx + ((lx >> 31) as i32);
            lx = lx.wrapping_add(lx);
            iy -= 1;
        }
        if iy >= -1022 {
            hx = (hx - 0x0010_0000) | ((iy + 1023) << 20);
            let out_bits = (((hx | sx) as u32 as u64) << 32) | (lx as u64);
            f64::from_bits(out_bits)
        } else {
            let n = -1022 - iy;
            if n <= 20 {
                lx = (lx >> n) | ((hx as u32) << (32 - n));
                hx >>= n;
            } else if n <= 31 {
                lx = ((hx as u32) << (32 - n)) | (lx >> n);
                hx = sx;
            } else {
                lx = (hx as u32) >> (n - 32);
                hx = sx;
            }
            let out_bits = (((hx | sx) as u32 as u64) << 32) | (lx as u64);
            f64::from_bits(out_bits) * ONE
        }
    }

    /// Mirrors `SharedRuntime::drem(jdouble x, jdouble y)` (Java `drem` bytecode).
    #[inline]
    pub fn drem(x: f64, y: f64) -> f64 {
        Self::fmod_winx64(x, y)
    }

    /// Mirrors `SharedRuntime::frem(jfloat x, jfloat y)` (Java `frem` bytecode).
    #[inline]
    pub fn frem(x: f32, y: f32) -> f32 {
        Self::fmod_winx64(x as f64, y as f64) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drem_frem_ieee754() {
        assert_eq!(SharedRuntime::drem(5.5, 2.0), 1.5);
        assert_eq!(SharedRuntime::drem(-5.5, 2.0), -1.5);
        assert_eq!(SharedRuntime::drem(5.5, -2.0), 1.5);
        assert_eq!(SharedRuntime::drem(-5.5, -2.0), -1.5);

        // Exact multiples preserve sign of x
        let pzero = SharedRuntime::drem(6.0, 3.0);
        assert_eq!(pzero, 0.0);
        assert!(pzero.is_sign_positive());

        let nzero = SharedRuntime::drem(-6.0, 3.0);
        assert_eq!(nzero, 0.0);
        assert!(nzero.is_sign_negative());

        // Edge cases: NaN, Infinity, zero divisor
        assert!(SharedRuntime::drem(1.0, 0.0).is_nan());
        assert!(SharedRuntime::drem(f64::INFINITY, 2.0).is_nan());
        assert!(SharedRuntime::drem(f64::NAN, 2.0).is_nan());
        assert!(SharedRuntime::drem(2.0, f64::NAN).is_nan());
        assert_eq!(SharedRuntime::drem(3.25, f64::INFINITY), 3.25);

        // Subnormal handling
        let min_sub = f64::from_bits(1);
        assert_eq!(SharedRuntime::drem(min_sub, 1.0), min_sub);

        // f32 frem
        assert_eq!(SharedRuntime::frem(7.5f32, 2.0f32), 1.5f32);
    }
}
