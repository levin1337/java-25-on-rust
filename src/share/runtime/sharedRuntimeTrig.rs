/*
 * Port of OpenJDK 25 HotSpot SharedRuntimeTrig (share/runtime/sharedRuntimeTrig.cpp)
 *
 * Exact IEEE-754 fdlibm-compatible `dsin`, `dcos`, `dtan` matching HotSpot's
 * `SharedRuntime::dsin`, `SharedRuntime::dcos`, and `SharedRuntime::dtan`
 * transcendental intrinsics (Payne-Hanek `rem_pio2` + minimax kernels).
 */

use super::sharedRuntimeMath::{copysign_a, high, low, scalbn_a, set_high, set_low};

// ===========================================================================
// Constants for kernel_sin, kernel_cos, kernel_tan, and rem_pio2 (fdlibm)
// ===========================================================================

const HALF: f64 = 5.00000000000000000000e-01; // 0x3FE00000, 0x00000000
const ONE: f64 = 1.00000000000000000000e+00; // 0x3FF00000, 0x00000000
const ZERO: f64 = 0.0;

// kernel_sin polynomial coefficients
const S1: f64 = -1.66666666666666324348e-01; // 0xBFC55555, 0x55555549
const S2: f64 = 8.33333333332248946124e-03; // 0x3F811111, 0x1110F8A6
const S3: f64 = -1.98412698298579493134e-04; // 0xBF2A01A0, 0x19C161D5
const S4: f64 = 2.75573137070700676789e-06; // 0x3EC71DE3, 0x57B1FE7D
const S5: f64 = -2.50507602534068634195e-08; // 0xBE5AE5E6, 0x8A2B9CEB
const S6: f64 = 1.58969099521155010221e-10; // 0x3DE5D93A, 0x5ACFD57C

// kernel_cos polynomial coefficients
const C1: f64 = 4.16666666666666019037e-02; // 0x3FA55555, 0x5555554C
const C2: f64 = -1.38888888888741095749e-03; // 0xBF56C16C, 0x16C15177
const C3: f64 = 2.48015872894767294178e-05; // 0x3EFA01A0, 0x19CB1590
const C4: f64 = -2.75573143513906633035e-07; // 0xBE927E4F, 0x809C52AD
const C5: f64 = 2.08757232129817482790e-09; // 0x3E21EE9E, 0xBDB4B1C4
const C6: f64 = -1.13596475577881948265e-11; // 0xBDA8FAE9, 0xBE8838D4

// kernel_tan polynomial coefficients
const PIO4: f64 = 7.85398163397448278999e-01; // 0x3FE921FB, 0x54442D18
const PIO4LO: f64 = 3.06161699786838301793e-17; // 0x3C81A626, 0x33145C07
const T: [f64; 13] = [
    3.33333333333334091986e-01,  // 0x3FD55555, 0x55555563
    1.33333333333201242699e-01,  // 0x3FC11111, 0x1110FE7A
    5.39682539762260521377e-02,  // 0x3FABA1BA, 0x1BB341FE
    2.18694882948595424599e-02,  // 0x3F9664F4, 0x8406D637
    8.86323982359930005737e-03,  // 0x3F8226E3, 0xE96E8493
    3.59207910759131235356e-03,  // 0x3F6D6D22, 0xC9560328
    1.45620945432529025516e-03,  // 0x3F57DBC8, 0xFEE08315
    5.88041240820264096874e-04,  // 0x3F4344D8, 0xF2F26501
    2.46463134818469906812e-04,  // 0x3F3026F7, 0x1A8D1068
    7.81794442939557092300e-05,  // 0x3F147E88, 0xA03792A6
    7.14072491382608190305e-05,  // 0x3F12B80F, 0x32F0A7E9
    -1.85586374855275456654e-05, // 0xBEF375CB, 0xDB605373
    2.59073051863633712884e-05,  // 0x3EFB2A70, 0x74BF7AD4
];

// rem_pio2 constants
const TWO24: f64 = 1.67772160000000000000e+07; // 0x41700000, 0x00000000
const TWON24: f64 = 5.96046447753906250000e-08; // 0x3E700000, 0x00000000
const INVPIO2: f64 = 6.36619772367581382433e-01; // 0x3FE45F30, 0x6DC9C883
const PIO2_1: f64 = 1.57079632673412561417e+00; // 0x3FF921FB, 0x54400000
const PIO2_1T: f64 = 6.07710050650619224932e-11; // 0x3DD0B461, 0x1A626331
const PIO2_2: f64 = 6.07710050630396597660e-11; // 0x3DD0B461, 0x1A600000
const PIO2_2T: f64 = 2.02226624879595063154e-21; // 0x3BA3198A, 0x2E037073
const PIO2_3: f64 = 2.02226624871116645580e-21; // 0x3BA3198A, 0x2E000000
const PIO2_3T: f64 = 8.47842766036889956997e-32; // 0x397B839A, 0x252049C1

// 2/pi in 24-bit chunks for Payne-Hanek range reduction (fdlibm two_over_pi)
const TWO_OVER_PI: [i32; 66] = [
    0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62,
    0x95993C, 0x439041, 0xFE5163, 0xABDEBB, 0xC561B7, 0x246E3A,
    0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129,
    0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41,
    0x3991D6, 0x398353, 0x39F49C, 0x845F8B, 0xBDF928, 0x3B1FF8,
    0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D, 0x367ECF,
    0x27CB09, 0xB74F46, 0x3F669E, 0x5FEA2D, 0x7527BA, 0xC7EBE5,
    0xF17B3D, 0x0739F7, 0x8A5292, 0xEA6BFB, 0x5FB11F, 0x8D5D08,
    0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20, 0x9AF436, 0x1DA9E3,
    0x91615E, 0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880,
    0x4D7327, 0x310606, 0x1556CA, 0x73A8C9, 0x60E27B, 0xC08C6B,
];

const NP_IO2_HW: [i32; 32] = [
    0x3FF921FB, 0x400921FB, 0x4012D97C, 0x401921FB, 0x401F6A7A, 0x4022D97C,
    0x4025FDBB, 0x402921FB, 0x402C463A, 0x402F6A7A, 0x4031475C, 0x4032D97C,
    0x40346B9C, 0x4035FDBB, 0x40378FDB, 0x403921FB, 0x403AB41B, 0x403C463A,
    0x403DD85A, 0x403F6A7A, 0x40407E4C, 0x4041475C, 0x4042106C, 0x4042D97C,
    0x4043A28C, 0x40446B9C, 0x404534AC, 0x4045FDBB, 0x4046C6CB, 0x40478FDB,
    0x404858EB, 0x404921FB,
];

const INIT_JK: [i32; 4] = [2, 3, 4, 6];
const PIO2_TBL: [f64; 8] = [
    1.57079625129699707031e+00, // 0x3FF921FB, 0x40000000
    7.54978941586159635335e-08, // 0x3E74442D, 0x00000000
    5.39030252995776476554e-15, // 0x3CF84698, 0x80000000
    3.28200341580791294123e-22, // 0x3B78CC51, 0x60000000
    1.27065575308067607349e-29, // 0x39F01B83, 0x80000000
    1.22933308981111328932e-36, // 0x387A2520, 0x40000000
    2.73370053816464559624e-44, // 0x36E38222, 0x80000000
    2.16741683877804819444e-51, // 0x3569F31D, 0x00000000
];

/// `__kernel_sin(x, y, iy)` — computes `sin(x + y)` on `[-pi/4, pi/4]`.
pub fn kernel_sin(x: f64, y: f64, iy: i32) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix < 0x3e40_0000 {
        // |x| < 2^-27
        if (x as i32) == 0 {
            return x;
        }
    }
    let z = x * x;
    let v = z * x;
    let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
    if iy == 0 {
        x + v * (S1 + z * r)
    } else {
        x - ((z * (HALF * y - v * r) - y) - v * S1)
    }
}

/// `__kernel_cos(x, y)` — computes `cos(x + y)` on `[-pi/4, pi/4]`.
pub fn kernel_cos(x: f64, y: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix < 0x3e40_0000 {
        // |x| < 2^-27
        if (x as i32) == 0 {
            return ONE;
        }
    }
    let z = x * x;
    let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
    if ix < 0x3FD3_3333 {
        // |x| < 0.3
        ONE - (0.5 * z - (z * r - x * y))
    } else {
        let qx = if ix > 0x3fe9_0000 {
            // x > 0.78125
            0.28125
        } else {
            let mut q = ZERO;
            set_high(&mut q, ix - 0x0020_0000);
            set_low(&mut q, 0);
            q
        };
        let hz = 0.5 * z - qx;
        let a = ONE - qx;
        a - (hz - (z * r - x * y))
    }
}

/// `__kernel_tan(x, y, iy)` — computes `tan(x + y)` (`iy == 1`) or `-cot(x + y)` (`iy == -1`).
pub fn kernel_tan(mut x: f64, mut y: f64, iy: i32) -> f64 {
    let hx = high(x);
    let ix = hx & 0x7fff_ffff;
    if ix < 0x3e30_0000 {
        // x < 2^-28
        if (x as i32) == 0 {
            if ((ix | low(x)) | (iy + 1)) == 0 {
                return ONE / x.abs();
            } else if iy == 1 {
                return x;
            } else {
                let w = x + y;
                let mut z = w;
                set_low(&mut z, 0);
                let v = y - (z - x);
                let a = -ONE / w;
                let mut t = a;
                set_low(&mut t, 0);
                let s = ONE + t * z;
                return t + a * (s + t * v);
            }
        }
    }
    if ix >= 0x3FE5_9428 {
        // |x| >= 0.6744
        if hx < 0 {
            x = -x;
            y = -y;
        }
        let z = PIO4 - x;
        let w = PIO4LO - y;
        x = z + w;
        y = 0.0;
    }
    let z = x * x;
    let w = z * z;
    let r = T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * (T[9] + w * T[11]))));
    let v = z * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * (T[10] + w * T[12])))));
    let s = z * x;
    let r = y + z * (s * (r + v) + y);
    let r = r + T[0] * s;
    let w = x + r;
    if ix >= 0x3FE5_9428 {
        let v = iy as f64;
        return (1 - ((hx >> 30) & 2)) as f64
            * (v - 2.0 * (x - (w * w / (w + v) - r)));
    }
    if iy == 1 {
        w
    } else {
        let z = w;
        let mut z_hi = z;
        set_low(&mut z_hi, 0);
        let v = r - (z_hi - x);
        let a = -ONE / w;
        let mut t = a;
        set_low(&mut t, 0);
        let s = ONE + t * z_hi;
        t + a * (s + t * v)
    }
}

/// `__kernel_rem_pio2` — multi-precision Payne-Hanek range reduction modulo `pi/2`.
fn kernel_rem_pio2(x: &[f64], y: &mut [f64; 2], e0: i32, nx: usize, prec: usize) -> i32 {
    let mut jk = INIT_JK[prec];
    let jp = jk;
    let jx = (nx as i32) - 1;
    let jv = ((e0 - 3) / 24).max(0);
    let mut q0 = e0 - 24 * (jv + 1);

    let mut f = [0.0f64; 20];
    let mut j = jv - jx;
    let m = jx + jk;
    for i in 0..=m {
        f[i as usize] = if j < 0 {
            ZERO
        } else {
            TWO_OVER_PI[j as usize] as f64
        };
        j += 1;
    }

    let mut q = [0.0f64; 20];
    for i in 0..=jk {
        let mut fw = 0.0;
        for jj in 0..=jx {
            fw += x[jj as usize] * f[(jx + i - jj) as usize];
        }
        q[i as usize] = fw;
    }

    let mut jz = jk;
    let mut iq = [0i32; 20];
    let mut n: i32;
    let mut ih: i32;
    let mut z: f64;

    loop {
        let mut i = 0i32;
        let mut j = jz;
        z = q[jz as usize];
        while j > 0 {
            let fw = (TWON24 * z) as i32 as f64;
            iq[i as usize] = (z - TWO24 * fw) as i32;
            z = q[(j - 1) as usize] + fw;
            i += 1;
            j -= 1;
        }

        z = scalbn_a(z, q0);
        z -= 8.0 * (z * 0.125).floor();
        n = z as i32;
        z -= n as f64;
        ih = 0;

        if q0 > 0 {
            let i_bits = iq[(jz - 1) as usize] >> (24 - q0);
            n += i_bits;
            iq[(jz - 1) as usize] -= i_bits << (24 - q0);
            ih = iq[(jz - 1) as usize] >> (23 - q0);
        } else if q0 == 0 {
            ih = iq[(jz - 1) as usize] >> 23;
        } else if z >= 0.5 {
            ih = 2;
        }

        if ih > 0 {
            n += 1;
            let mut carry = 0i32;
            for idx in 0..jz {
                let j_val = iq[idx as usize];
                if carry == 0 {
                    if j_val != 0 {
                        carry = 1;
                        iq[idx as usize] = 0x100_0000 - j_val;
                    }
                } else {
                    iq[idx as usize] = 0xff_ffff - j_val;
                }
            }
            if q0 > 0 {
                match q0 {
                    1 => iq[(jz - 1) as usize] &= 0x7f_ffff,
                    2 => iq[(jz - 1) as usize] &= 0x3f_ffff,
                    _ => {}
                }
            }
            if ih == 2 {
                z = ONE - z;
                if carry != 0 {
                    z -= scalbn_a(ONE, q0);
                }
            }
        }

        if z == ZERO {
            let mut j_check = 0i32;
            for idx in (jk..jz).rev() {
                j_check |= iq[idx as usize];
            }
            if j_check == 0 {
                let mut k = 1i32;
                while iq[(jk - k) as usize] == 0 {
                    k += 1;
                }
                for idx in (jz + 1)..=(jz + k) {
                    f[(jx + idx) as usize] = TWO_OVER_PI[(jv + idx) as usize] as f64;
                    let mut fw = 0.0;
                    for jj in 0..=jx {
                        fw += x[jj as usize] * f[(jx + idx - jj) as usize];
                    }
                    q[idx as usize] = fw;
                }
                jz += k;
                continue;
            }
        }
        break;
    }

    if z == ZERO {
        jz -= 1;
        q0 -= 24;
        while iq[jz as usize] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        z = scalbn_a(z, -q0);
        if z >= TWO24 {
            let fw = (TWON24 * z) as i32 as f64;
            iq[jz as usize] = (z - TWO24 * fw) as i32;
            jz += 1;
            q0 += 24;
            iq[jz as usize] = fw as i32;
        } else {
            iq[jz as usize] = z as i32;
        }
    }

    let mut fw = scalbn_a(ONE, q0);
    for idx in (0..=jz).rev() {
        q[idx as usize] = fw * (iq[idx as usize] as f64);
        fw *= TWON24;
    }

    let mut fq = [0.0f64; 20];
    for idx in (0..=jz).rev() {
        let mut s = 0.0;
        let mut k = 0i32;
        while k <= jp && k <= jz - idx {
            s += PIO2_TBL[k as usize] * q[(idx + k) as usize];
            k += 1;
        }
        fq[(jz - idx) as usize] = s;
    }

    match prec {
        0 => {
            let mut s = 0.0;
            for idx in (0..=jz).rev() {
                s += fq[idx as usize];
            }
            y[0] = if ih == 0 { s } else { -s };
        }
        1 | 2 => {
            let mut s = 0.0;
            for idx in (0..=jz).rev() {
                s += fq[idx as usize];
            }
            y[0] = if ih == 0 { s } else { -s };
            let mut s2 = fq[0] - s;
            for idx in 1..=jz {
                s2 += fq[idx as usize];
            }
            y[1] = if ih == 0 { s2 } else { -s2 };
        }
        _ => {
            for idx in (1..=jz).rev() {
                let s = fq[(idx - 1) as usize] + fq[idx as usize];
                fq[idx as usize] += fq[(idx - 1) as usize] - s;
                fq[(idx - 1) as usize] = s;
            }
            for idx in (2..=jz).rev() {
                let s = fq[(idx - 1) as usize] + fq[idx as usize];
                fq[idx as usize] += fq[(idx - 1) as usize] - s;
                fq[(idx - 1) as usize] = s;
            }
            let mut s = 0.0;
            for idx in (2..=jz).rev() {
                s += fq[idx as usize];
            }
            if ih == 0 {
                y[0] = fq[0];
                y[1] = fq[1];
            } else {
                y[0] = -fq[0];
                y[1] = -fq[1];
            }
            let _ = s;
        }
    }
    let _ = jk;
    n & 7
}

/// `__ieee754_rem_pio2(x, y)` — reduces `x` modulo `pi/2` into `y[0] + y[1]`.
pub fn rem_pio2(x: f64, y: &mut [f64; 2]) -> i32 {
    let hx = high(x);
    let ix = hx & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        // |x| ~<= pi/4, no need for reduction
        y[0] = x;
        y[1] = 0.0;
        return 0;
    }
    if ix < 0x4002_d97c {
        // |x| < 3pi/4, special case with n = +-1
        if hx > 0 {
            let z = x - PIO2_1;
            if ix != 0x3ff9_21fb {
                y[0] = z - PIO2_1T;
                y[1] = (z - y[0]) - PIO2_1T;
            } else {
                let z = z - PIO2_2;
                y[0] = z - PIO2_2T;
                y[1] = (z - y[0]) - PIO2_2T;
            }
            return 1;
        } else {
            let z = x + PIO2_1;
            if ix != 0x3ff9_21fb {
                y[0] = z + PIO2_1T;
                y[1] = (z - y[0]) + PIO2_1T;
            } else {
                let z = z + PIO2_2;
                y[0] = z + PIO2_2T;
                y[1] = (z - y[0]) + PIO2_2T;
            }
            return -1;
        }
    }
    if ix <= 0x4139_21fb {
        // |x| ~<= 2^19*(pi/2), medium size
        let t = x.abs();
        let n = (t * INVPIO2 + HALF) as i32;
        let fn_val = n as f64;
        let mut r = t - fn_val * PIO2_1;
        let mut w = fn_val * PIO2_1T;
        if n < 32 && ix != NP_IO2_HW[(n - 1) as usize] {
            y[0] = r - w;
        } else {
            let j = ix >> 20;
            y[0] = r - w;
            let i = j - ((high(y[0]) >> 20) & 0x7ff);
            if i > 16 {
                let t2 = r;
                w = fn_val * PIO2_2;
                r = t2 - w;
                w = fn_val * PIO2_2T - ((t2 - r) - w);
                y[0] = r - w;
                let i2 = j - ((high(y[0]) >> 20) & 0x7ff);
                if i2 > 49 {
                    let t3 = r;
                    w = fn_val * PIO2_3;
                    r = t3 - w;
                    w = fn_val * PIO2_3T - ((t3 - r) - w);
                    y[0] = r - w;
                }
            }
        }
        y[1] = (r - y[0]) - w;
        if hx < 0 {
            y[0] = -y[0];
            y[1] = -y[1];
            return -n;
        } else {
            return n;
        }
    }
    if ix >= 0x7ff0_0000 {
        // x is Inf or NaN
        y[0] = x - x;
        y[1] = y[0];
        return 0;
    }

    // Large argument: Payne-Hanek multi-precision reduction
    let e0 = (ix >> 20) - 1046;
    let mut z = x;
    set_high(&mut z, ix - (e0 << 20));
    let mut tx = [0.0f64; 3];
    for item in tx.iter_mut().take(2) {
        *item = (z as i32) as f64;
        z = (z - *item) * TWO24;
    }
    tx[2] = z;
    let mut nx = 3usize;
    while nx > 1 && tx[nx - 1] == ZERO {
        nx -= 1;
    }
    let n = kernel_rem_pio2(&tx, y, e0, nx, 2);
    if hx < 0 {
        y[0] = -y[0];
        y[1] = -y[1];
        -n
    } else {
        n
    }
}

/// `SharedRuntime::dsin(x)` — exact IEEE-754 fdlibm `sin(x)`.
pub fn dsin(x: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        // |x| ~< pi/4
        kernel_sin(x, ZERO, 0)
    } else if ix >= 0x7ff0_0000 {
        // sin(Inf or NaN) is NaN
        x - x
    } else {
        let mut y = [0.0f64; 2];
        let n = rem_pio2(x, &mut y);
        match n & 3 {
            0 => kernel_sin(y[0], y[1], 1),
            1 => kernel_cos(y[0], y[1]),
            2 => -kernel_sin(y[0], y[1], 1),
            _ => -kernel_cos(y[0], y[1]),
        }
    }
}

/// `SharedRuntime::dcos(x)` — exact IEEE-754 fdlibm `cos(x)`.
pub fn dcos(x: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        // |x| ~< pi/4
        kernel_cos(x, ZERO)
    } else if ix >= 0x7ff0_0000 {
        // cos(Inf or NaN) is NaN
        x - x
    } else {
        let mut y = [0.0f64; 2];
        let n = rem_pio2(x, &mut y);
        match n & 3 {
            0 => kernel_cos(y[0], y[1]),
            1 => -kernel_sin(y[0], y[1], 1),
            2 => -kernel_cos(y[0], y[1]),
            _ => kernel_sin(y[0], y[1], 1),
        }
    }
}

/// `SharedRuntime::dtan(x)` — exact IEEE-754 fdlibm `tan(x)`.
pub fn dtan(x: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        // |x| ~< pi/4
        kernel_tan(x, ZERO, 1)
    } else if ix >= 0x7ff0_0000 {
        // tan(Inf or NaN) is NaN
        x - x
    } else {
        let mut y = [0.0f64; 2];
        let n = rem_pio2(x, &mut y);
        kernel_tan(y[0], y[1], 1 - ((n & 1) << 1))
    }
}

/// Helper re-export for `copysign` symmetry.
#[inline]
pub fn dcopysign(x: f64, y: f64) -> f64 {
    copysign_a(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsin_dcos_dtan_basic() {
        assert_eq!(dsin(0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(dsin(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(dcos(0.0), 1.0);
        assert_eq!(dtan(0.0).to_bits(), 0.0f64.to_bits());

        assert!((dsin(std::f64::consts::FRAC_PI_2) - 1.0).abs() < 1e-15);
        assert!(dcos(std::f64::consts::FRAC_PI_2).abs() < 1e-15);
        assert!((dtan(std::f64::consts::FRAC_PI_4) - 1.0).abs() < 1e-15);
        assert!((dsin(std::f64::consts::PI)).abs() < 1e-15);
        assert!((dcos(std::f64::consts::PI) + 1.0).abs() < 1e-15);
    }

    #[test]
    fn test_trig_large_and_special() {
        assert!(dsin(f64::NAN).is_nan());
        assert!(dsin(f64::INFINITY).is_nan());
        assert!(dcos(f64::NEG_INFINITY).is_nan());
        assert!(dtan(f64::INFINITY).is_nan());

        // Large argument Payne-Hanek range reduction
        let x = 1.0e22_f64;
        let s = dsin(x);
        let c = dcos(x);
        assert!((s * s + c * c - 1.0).abs() < 1e-14);
    }
}
