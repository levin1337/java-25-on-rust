/*
 * Port of OpenJDK 25 HotSpot SharedRuntimeTrans (share/runtime/sharedRuntimeTrans.cpp)
 *
 * Exact IEEE-754 fdlibm-compatible `dexp`, `dlog`, `dlog10`, `dpow` matching
 * HotSpot's `SharedRuntime::dexp`, `dlog`, `dlog10`, and `dpow` intrinsics.
 */

use super::sharedRuntimeMath::{copysign_a, high, low, scalbn_a, set_high, set_low};

// ===========================================================================
// Constants for dexp (fdlibm __ieee754_exp)
// ===========================================================================

const ONE: f64 = 1.0;
const HAL_F: [f64; 2] = [0.5, -0.5];
const HUGE_VAL: f64 = 1.0e+300;
const TWOM1000: f64 = 9.33263618503218878990e-302; // 2^-1000 = 0x01700000, 0x00000000
const O_THRESHOLD: f64 = 7.09782712893383973096e+02; // 0x40862E42, 0xFEFA39EF
const U_THRESHOLD: f64 = -7.45133219101941108420e+02; // 0xC0874910, 0xD52D3051
const LN2_HI: [f64; 2] = [
    6.93147180369123816490e-01,  // 0x3fe62e42, 0xfee00000
    -6.93147180369123816490e-01, // 0xbfe62e42, 0xfee00000
];
const LN2_LO: [f64; 2] = [
    1.90821492927058770002e-10,  // 0x3dea39ef, 0x35793c76
    -1.90821492927058770002e-10, // 0xbdea39ef, 0x35793c76
];
const INVLN2: f64 = 1.44269504088896338700e+00; // 0x3ff71547, 0x652b82fe
const P1: f64 = 1.66666666666666019037e-01; // 0x3FC55555, 0x5555553E
const P2: f64 = -2.77777777770155933842e-03; // 0xBF66C16C, 0x16BEBD93
const P3: f64 = 6.61375632143793436117e-05; // 0x3F11566A, 0xAF25DE2C
const P4: f64 = -1.65339022054652515390e-06; // 0xBEBBBD41, 0xC5D26BF1
const P5: f64 = 4.13813679705723846039e-08; // 0x3E663769, 0x72BEA4D0

/// `SharedRuntime::dexp(x)` — exact IEEE-754 fdlibm `exp(x)`.
pub fn dexp(x: f64) -> f64 {
    let hx = high(x);
    let xsb = ((hx as u32) >> 31) as usize;
    let hx_abs = hx & 0x7fff_ffff;

    if hx_abs >= 0x4086_2E42 {
        // |x| >= 709.78...
        if hx_abs >= 0x7ff0_0000 {
            if ((hx_abs & 0xfffff) | low(x)) != 0 {
                return x + x; // NaN
            } else {
                return if xsb == 0 { x } else { 0.0 }; // exp(+-inf)={inf,0}
            }
        }
        if x > O_THRESHOLD {
            return HUGE_VAL * HUGE_VAL; // overflow
        }
        if x < U_THRESHOLD {
            return TWOM1000 * TWOM1000; // underflow
        }
    }

    let (k, hi, lo) = if hx_abs > 0x3fd6_2e42 {
        // |x| > 0.5 ln2
        let k = if hx_abs < 0x3FF0_A2B2 {
            // |x| < 1.5 ln2
            1 - (xsb as i32) - (xsb as i32)
        } else {
            (INVLN2 * x + HAL_F[xsb]) as i32
        };
        let t = k as f64;
        if hx_abs < 0x3FF0_A2B2 {
            (k, x - LN2_HI[xsb], LN2_LO[xsb])
        } else {
            (k, x - t * LN2_HI[0], t * LN2_LO[0])
        }
    } else if hx_abs < 0x3e30_0000 {
        // |x| < 2^-28
        if HUGE_VAL + x > ONE {
            return ONE + x;
        }
        (0, 0.0, 0.0)
    } else {
        (0, 0.0, 0.0)
    };

    let x_red = if hx_abs > 0x3fd6_2e42 { hi - lo } else { x };
    let t = x_red * x_red;
    let c = x_red - t * (P1 + t * (P2 + t * (P3 + t * (P4 + t * P5))));
    if k == 0 {
        return ONE - ((x_red * c) / (c - 2.0) - x_red);
    }
    let mut y = ONE - ((lo - (x_red * c) / (2.0 - c)) - hi);
    if k >= -1021 {
        let hy = high(y);
        set_high(&mut y, hy + (k << 20));
        y
    } else {
        let hy = high(y);
        set_high(&mut y, hy + ((k + 1000) << 20));
        y * TWOM1000
    }
}

// ===========================================================================
// Constants for dlog (fdlibm __ieee754_log)
// ===========================================================================

const LN2_HI_LOG: f64 = 6.93147180369123816490e-01; // 0x3fe62e42, 0xfee00000
const LN2_LO_LOG: f64 = 1.90821492927058770002e-10; // 0x3dea39ef, 0x35793c76
const TWO54: f64 = 1.80143985094819840000e+16; // 0x43500000, 0x00000000
const LG1: f64 = 6.666666666666735130e-01; // 0x3FE55555, 0x55555593
const LG2: f64 = 3.999999999940941908e-01; // 0x3FD99999, 0x9997FA04
const LG3: f64 = 2.857142874366239149e-01; // 0x3FD24924, 0x94229359
const LG4: f64 = 2.222219843214978396e-01; // 0x3FCC71C5, 0x1D8E78AF
const LG5: f64 = 1.818357216161805012e-01; // 0x3FC74664, 0x96CB03DE
const LG6: f64 = 1.531383769920937332e-01; // 0x3FC39A09, 0xD078C69F
const LG7: f64 = 1.479819860511658591e-01; // 0x3FC2F112, 0xDF3E5244
const ZERO: f64 = 0.0;

/// `SharedRuntime::dlog(x)` — exact IEEE-754 fdlibm `log(x)`.
pub fn dlog(mut x: f64) -> f64 {
    let mut hx = high(x);
    let lx = low(x);

    let mut k = 0i32;
    if hx < 0x0010_0000 {
        // x < 2^-1022
        if ((hx & 0x7fff_ffff) | lx) == 0 {
            return -TWO54 / ZERO; // log(+-0) = -inf
        }
        if hx < 0 {
            return (x - x) / ZERO; // log(-#) = NaN
        }
        k -= 54;
        x *= TWO54; // subnormal number, scale up x
        hx = high(x);
    }
    if hx >= 0x7ff0_0000 {
        return x + x;
    }
    k += (hx >> 20) - 1023;
    hx &= 0x000f_ffff;
    let i = (hx + 0x95f64) & 0x10_0000;
    set_high(&mut x, hx | (i ^ 0x3ff0_0000)); // normalize x or x/2
    k += i >> 20;
    let f = x - 1.0;
    if (0x000f_ffff & (2 + hx)) < 3 {
        // |f| < 2^-20
        if f == ZERO {
            if k == 0 {
                return ZERO;
            } else {
                let dk = k as f64;
                return dk * LN2_HI_LOG + dk * LN2_LO_LOG;
            }
        }
        let r = f * f * (0.5 - 0.33333333333333333 * f);
        if k == 0 {
            return f - r;
        } else {
            let dk = k as f64;
            return dk * LN2_HI_LOG - ((r - dk * LN2_LO_LOG) - f);
        }
    }
    let s = f / (2.0 + f);
    let dk = k as f64;
    let z = s * s;
    let i = hx - 0x6147a;
    let w = z * z;
    let j = 0x6b851 - hx;
    let t1 = w * (LG2 + w * (LG4 + w * LG6));
    let t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    let i = i | j;
    let r = t2 + t1;
    if i > 0 {
        let hfsq = 0.5 * f * f;
        if k == 0 {
            f - (hfsq - s * (hfsq + r))
        } else {
            dk * LN2_HI_LOG - ((hfsq - (s * (hfsq + r) + dk * LN2_LO_LOG)) - f)
        }
    } else if k == 0 {
        f - s * (f - r)
    } else {
        dk * LN2_HI_LOG - ((s * (f - r) - dk * LN2_LO_LOG) - f)
    }
}

// ===========================================================================
// Constants for dlog10 (fdlibm __ieee754_log10)
// ===========================================================================

const IVLN10: f64 = 4.34294481903251816668e-01; // 0x3FDBCB7B, 0x1526E50E
const LOG10_2HI: f64 = 3.01029995663611771306e-01; // 0x3FD34413, 0x509F6000
const LOG10_2LO: f64 = 3.69423907715893078616e-13; // 0x3D59FEF3, 0x11F12B36

/// `SharedRuntime::dlog10(x)` — exact IEEE-754 fdlibm `log10(x)`.
pub fn dlog10(mut x: f64) -> f64 {
    let mut hx = high(x);
    let lx = low(x);

    let mut k = 0i32;
    if hx < 0x0010_0000 {
        if ((hx & 0x7fff_ffff) | lx) == 0 {
            return -TWO54 / ZERO; // log10(+-0) = -inf
        }
        if hx < 0 {
            return (x - x) / ZERO; // log10(-#) = NaN
        }
        k -= 54;
        x *= TWO54;
        hx = high(x);
    }
    if hx >= 0x7ff0_0000 {
        return x + x;
    }
    k += (hx >> 20) - 1023;
    let i = ((k as u32) & 0x8000_0000) >> 31;
    hx = (hx & 0x000f_ffff) | ((0x3ff - (i as i32)) << 20);
    let y = (k + (i as i32)) as f64;
    set_high(&mut x, hx);
    let z = y * LOG10_2LO + IVLN10 * dlog(x);
    z + y * LOG10_2HI
}

// ===========================================================================
// dpow (fdlibm __ieee754_pow / Java StrictMath.pow semantics)
// ===========================================================================

const BP: [f64; 2] = [1.0, 1.5];
const DP_H: [f64; 2] = [0.0, 5.84962487220764160156e-01]; // 0x3FE2B803, 0x40000000
const DP_L: [f64; 2] = [0.0, 1.35003920212974897128e-08]; // 0x3E4CFDEB, 0x43CFD006
const L1: f64 = 5.99999999999994648725e-01;
const L2: f64 = 4.28571428578550184252e-01;
const L3: f64 = 3.33333329818377432918e-01;
const L4: f64 = 2.72728123808534006489e-01;
const L5: f64 = 2.30660745775601754227e-01;
const L6: f64 = 2.06975017800338417784e-01;
const LG2_POW: f64 = 6.93147180559945286227e-01;
const LG2_H: f64 = 6.93147182464599609375e-01;
const LG2_L: f64 = -1.90465429995776804525e-09;
const OVT: f64 = 8.0085662595372944372e-0017;
const CP: f64 = 9.61796693925975554329e-01;
const CP_H: f64 = 9.61796700954437255859e-01;
const CP_L: f64 = -7.02846165095275826516e-09;
const IVLN2: f64 = 1.44269504088896338700e+00;
const IVLN2_H: f64 = 1.44269502162933349609e+00;
const IVLN2_L: f64 = 1.92596299112661746887e-08;
const TWO53: f64 = 9007199254740992.0; // 0x43400000, 0x00000000

/// `SharedRuntime::dpow(x, y)` — exact IEEE-754 / JLS `StrictMath.pow(x, y)`.
pub fn dpow(x: f64, y: f64) -> f64 {
    let hx = high(x);
    let lx = low(x);
    let hy = high(y);
    let ly = low(y);
    let ix = hx & 0x7fff_ffff;
    let iy = hy & 0x7fff_ffff;

    // y == zero: x**0 = 1
    if (iy | ly) == 0 {
        return ONE;
    }

    // +-NaN return x+y
    if ix > 0x7ff0_0000
        || ((ix == 0x7ff0_0000) && (lx != 0))
        || iy > 0x7ff0_0000
        || ((iy == 0x7ff0_0000) && (ly != 0))
    {
        return x + y;
    }

    // Determine if y is an odd int when x < 0
    // yisint = 0 ... y is not an integer
    // yisint = 1 ... y is an odd int
    // yisint = 2 ... y is an even int
    let mut yisint = 0i32;
    if hx < 0 {
        if iy >= 0x4340_0000 {
            yisint = 2; // even integer y
        } else if iy >= 0x3ff0_0000 {
            let k = (iy >> 20) - 0x3ff; // exponent
            if k > 20 {
                let j = (ly as u32) >> (52 - k);
                if (j << (52 - k)) == (ly as u32) {
                    yisint = 2 - ((j & 1) as i32);
                }
            } else if ly == 0 {
                let j = (iy as u32) >> (20 - k);
                if (j << (20 - k)) == (iy as u32) {
                    yisint = 2 - ((j & 1) as i32);
                }
            }
        }
    }

    // Special values of y
    if ly == 0 {
        if iy == 0x7ff0_0000 {
            // y is +-inf
            if ((ix - 0x3ff0_0000) | lx) == 0 {
                return y - y; // (+-1)**+-inf = NaN (JLS)
            } else if ix >= 0x3ff0_0000 {
                return if hy >= 0 { y } else { ZERO };
            } else {
                return if hy >= 0 { ZERO } else { -y };
            }
        }
        if iy == 0x3ff0_0000 {
            return if hy < 0 { ONE / x } else { x };
        }
        if hy == 0x4000_0000 {
            return x * x;
        }
        if hy == 0x3fe0_0000 && hx >= 0 {
            return x.sqrt();
        }
    }

    let mut ax = x.abs();
    // Special values of x
    if lx == 0 && (ix == 0x7ff0_0000 || ix == 0 || ix == 0x3ff0_0000) {
        let mut z = ax;
        if hy < 0 {
            z = ONE / z;
        }
        if hx < 0 {
            if ((ix - 0x3ff0_0000) | yisint) == 0 {
                z = (z - z) / (z - z); // (-1)**non-int is NaN
            } else if yisint == 1 {
                z = -z;
            }
        }
        return z;
    }

    let mut s = ONE;
    if hx < 0 {
        if yisint == 0 {
            return (x - x) / (x - x); // (-anything)**non-int is NaN
        }
        if yisint == 1 {
            s = -ONE;
        }
    }

    // Huge y
    if iy > 0x41e0_0000 {
        if iy > 0x43f0_0000 {
            if ix <= 0x3fefffff {
                return if hy < 0 {
                    HUGE_VAL * HUGE_VAL
                } else {
                    TWOM1000 * TWOM1000
                };
            }
            if ix >= 0x3ff00000 {
                return if hy > 0 {
                    HUGE_VAL * HUGE_VAL
                } else {
                    TWOM1000 * TWOM1000
                };
            }
        }
        if ix < 0x3fefffff {
            return if hy < 0 {
                s * HUGE_VAL * HUGE_VAL
            } else {
                s * TWOM1000 * TWOM1000
            };
        }
        if ix > 0x3ff00000 {
            return if hy > 0 {
                s * HUGE_VAL * HUGE_VAL
            } else {
                s * TWOM1000 * TWOM1000
            };
        }
        let t = ax - ONE;
        let w = (t * t) * (0.5 - t * (0.3333333333333333333333 - t * 0.25));
        let u = IVLN2_H * t;
        let v = t * IVLN2_L - w * IVLN2;
        let mut t1 = u + v;
        set_low(&mut t1, 0);
        let t2 = v - (t1 - u);
        return pow_exp_stage(s, y, t1, t2);
    }

    let mut n = 0i32;
    let mut ix_work = ix;
    if ix_work < 0x0010_0000 {
        ax *= TWO53;
        n -= 53;
        ix_work = high(ax);
    }
    n += (ix_work >> 20) - 0x3ff;
    let j = ix_work & 0x000f_ffff;
    ix_work = j | 0x3ff0_0000;
    let k = if j <= 0x3988E {
        0usize
    } else if j < 0xBB67A {
        1usize
    } else {
        n += 1;
        ix_work -= 0x0010_0000;
        0usize
    };
    set_high(&mut ax, ix_work);

    // Compute ss = s_h + s_l = (x - 1)/(x + 1) or (x - 1.5)/(x + 1.5)
    let u = ax - BP[k];
    let v = ONE / (ax + BP[k]);
    let ss = u * v;
    let mut s_h = ss;
    set_low(&mut s_h, 0);
    let mut t_h = ZERO;
    set_high(&mut t_h, ((ix_work >> 1) | 0x2000_0000) + 0x0008_0000 + ((k as i32) << 18));
    let t_l = ax - (t_h - BP[k]);
    let s_l = v * ((u - s_h * t_h) - s_h * t_l);

    let s2 = ss * ss;
    let r = s2 * s2 * (L1 + s2 * (L2 + s2 * (L3 + s2 * (L4 + s2 * (L5 + s2 * L6)))));
    let r = r + s_l * (s_h + ss);
    let s2 = s_h * s_h;
    let mut t_h = 3.0 + s2 + r;
    set_low(&mut t_h, 0);
    let t_l = r - ((t_h - 3.0) - s2);

    let u = s_h * t_h;
    let v = s_l * t_h + t_l * ss;
    let mut p_h = u + v;
    set_low(&mut p_h, 0);
    let p_l = v - (p_h - u);
    let z_h = CP_H * p_h;
    let z_l = CP_L * p_h + p_l * CP + DP_L[k];

    let t = n as f64;
    let mut t1 = ((z_h + z_l) + DP_H[k]) + t;
    set_low(&mut t1, 0);
    let t2 = z_l - (((t1 - t) - DP_H[k]) - z_h);

    pow_exp_stage(s, y, t1, t2)
}

fn pow_exp_stage(s: f64, y: f64, t1: f64, t2: f64) -> f64 {
    let mut y1 = y;
    set_low(&mut y1, 0);
    let p_l = (y - y1) * t1 + y * t2;
    let p_h = y1 * t1;
    let z = p_l + p_h;
    let j = high(z);
    let i = low(z);
    if j >= 0x4090_0000 {
        if ((j - 0x4090_0000) | i) != 0 {
            return s * HUGE_VAL * HUGE_VAL; // overflow
        } else if p_l + OVT > z - p_h {
            return s * HUGE_VAL * HUGE_VAL; // overflow
        }
    } else if (j & 0x7fff_ffff) >= 0x4090_cc00 {
        if ((j - (0xc090_cc00u32 as i32)) | i) != 0 {
            return s * TWOM1000 * TWOM1000; // underflow
        } else if p_l <= z - p_h {
            return s * TWOM1000 * TWOM1000; // underflow
        }
    }

    let i = j & 0x7fff_ffff;
    let k = (i >> 20) - 0x3ff;
    let mut n = 0i32;
    let mut z_work = z;
    if i > 0x3fe0_0000 {
        n = j + (0x0010_0000 >> (k + 1));
        let k2 = ((n & 0x7fff_ffff) >> 20) - 0x3ff;
        let mut t = ZERO;
        set_high(&mut t, n & !(0x000f_ffff >> k2));
        n = ((n & 0x000f_ffff) | 0x0010_0000) >> (20 - k2);
        if j < 0 {
            n = -n;
        }
        let p_h2 = p_h - t;
        let t_val = p_l + p_h2;
        let mut t_hi = t_val;
        set_low(&mut t_hi, 0);
        let u = t_hi * LG2_H;
        let v = (p_l - (t_hi - p_h2)) * LG2_POW + t_hi * LG2_L;
        z_work = u + v;
        let w = v - (z_work - u);
        let t_sq = z_work * z_work;
        let t1_p = z_work - t_sq * (P1 + t_sq * (P2 + t_sq * (P3 + t_sq * (P4 + t_sq * P5))));
        let r = (z_work * t1_p) / (t1_p - 2.0) - (w + z_work * w);
        z_work = ONE - (r - z_work);
        let j2 = high(z_work) + (n << 20);
        if (j2 >> 20) <= 0 {
            z_work = scalbn_a(z_work, n);
        } else {
            set_high(&mut z_work, j2);
        }
        return s * z_work;
    }

    let mut t_hi = z_work;
    set_low(&mut t_hi, 0);
    let u = t_hi * LG2_H;
    let v = (p_l - (t_hi - p_h)) * LG2_POW + t_hi * LG2_L;
    z_work = u + v;
    let w = v - (z_work - u);
    let t_sq = z_work * z_work;
    let t1_p = z_work - t_sq * (P1 + t_sq * (P2 + t_sq * (P3 + t_sq * (P4 + t_sq * P5))));
    let r = (z_work * t1_p) / (t1_p - 2.0) - (w + z_work * w);
    z_work = ONE - (r - z_work);
    let j2 = high(z_work) + (n << 20);
    if (j2 >> 20) <= 0 {
        z_work = scalbn_a(z_work, n);
    } else {
        set_high(&mut z_work, j2);
    }
    let _ = copysign_a;
    s * z_work
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dexp_dlog_dlog10() {
        assert_eq!(dexp(0.0), 1.0);
        assert!((dexp(1.0) - std::f64::consts::E).abs() < 1e-15);
        assert!(dexp(1000.0).is_infinite());
        assert_eq!(dexp(-1000.0), 0.0);
        assert!(dexp(f64::NAN).is_nan());

        assert_eq!(dlog(1.0), 0.0);
        assert!((dlog(std::f64::consts::E) - 1.0).abs() < 1e-15);
        assert!(dlog(0.0).is_infinite() && dlog(0.0).is_sign_negative());
        assert!(dlog(-1.0).is_nan());

        assert_eq!(dlog10(1.0), 0.0);
        assert!((dlog10(1000.0) - 3.0).abs() < 1e-14);
        assert!((dlog10(0.01) + 2.0).abs() < 1e-14);
    }

    #[test]
    fn test_dpow_cases() {
        assert_eq!(dpow(2.0, 0.0), 1.0);
        assert_eq!(dpow(f64::NAN, 0.0), 1.0);
        assert_eq!(dpow(2.0, 10.0), 1024.0);
        assert_eq!(dpow(-2.0, 3.0), -8.0);
        assert_eq!(dpow(-2.0, 4.0), 16.0);
        assert!(dpow(-2.0, 0.5).is_nan());
        assert!(dpow(1.0, f64::INFINITY).is_nan());
        assert!((dpow(9.0, 0.5) - 3.0).abs() < 1e-15);
        assert!((dpow(2.5, 3.2) - 2.5_f64.powf(3.2)).abs() < 1e-13);
    }
}
