use crate::tables::{LINEAR_STEPS, SRGB_TO_LINEAR};

/// linear 0.0-1.0 floating point to srgb 0-255 integer conversion.
pub fn linear_to_srgb(value: f32) -> u8 {
    if value.is_nan() {
        return 0;
    }
    // Floats that are not negative are ordered as their bits are.
    let bits = if value > 0.0 { value.to_bits() } else { 0 };
    let (mut low, mut high) = (0usize, LINEAR_STEPS.len());
    while low < high {
        let middle = (low + high) / 2;
        if LINEAR_STEPS[middle] <= bits {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low as u8 + 1
}

/// srgb 0-255 integer to linear 0.0-1.0 floating point conversion.
pub fn srgb_to_linear(value: u8) -> f32 {
    SRGB_TO_LINEAR[value as usize]
}

/// `val` to the power of 0.5, with its sign kept. The original calls `powf`, whose last bit depends
/// on the C library; no input's quantised result does (`oracle/` tries them all).
pub fn sign_sqrt(val: f32) -> f32 {
    val.abs().sqrt().copysign(val)
}

/// `val` squared, with its sign kept. The original's `powf(val, 2.0)` is the same for the 19 values
/// that reach it.
pub fn sign_square(val: f32) -> f32 {
    (val * val).copysign(val)
}

const HALF_PI: f64 = 1.570_796_326_794_896_6;
/// 2^24 / HALF_PI.
const HALF_PI_INVERSE: f64 = 10_680_707.430_881_744;
const COS: [f64; 4] = [
    -0.499_999_997_251_082_24,
    0.041_666_623_324_344_516,
    -0.001_388_676_379_437_604,
    0.000_024_390_450_703_564_542,
];
const SIN: [f64; 3] = [
    -0.166_666_549_437_010_84,
    0.008_332_178_146_138_854,
    -0.000_195_172_989_813_857_25,
];

/// The cosine as `cosf` of Arm's Optimized Routines rounds it (see NOTICE). glibc has the same routine, so
/// this is what the original gets from `f32::cos` on Linux. It is not always the nearest float.
pub fn cos(y: f32) -> f32 {
    let size = y.abs();
    // Compared as there, by sign-free exponent and top three bits of the fraction.
    let top = size.to_bits() >> 20;
    if top >= 120.0_f32.to_bits() >> 20 {
        // Out of reach: an argument here is at most 9 pi.
        return y.cos();
    }
    let x = f64::from(y);
    if top < std::f32::consts::FRAC_PI_4.to_bits() >> 20 {
        if top < 0x398 {
            return 1.0;
        }
        return cos_poly(x * x) as f32;
    }
    let n = ((x * HALF_PI_INVERSE) as i32 + 0x80_0000) >> 24;
    // Fused, as compilers make it on every processor that can.
    let x = f64::from(-n).mul_add(HALF_PI, x);
    let value = match n & 3 {
        0 => cos_poly(x * x),
        1 => sin_poly(-x, x * x),
        2 => -cos_poly(x * x),
        _ => sin_poly(x, x * x),
    };
    value as f32
}

fn cos_poly(x2: f64) -> f64 {
    let x4 = x2 * x2;
    let c2 = COS[2] + x2 * COS[3];
    let c1 = 1.0 + x2 * COS[0];
    let x6 = x4 * x2;
    let c = c1 + x4 * COS[1];
    c + x6 * c2
}

fn sin_poly(x: f64, x2: f64) -> f64 {
    let x3 = x * x2;
    let s1 = SIN[1] + x2 * SIN[2];
    let x7 = x3 * x2;
    let s = x + x3 * SIN[0];
    s + x7 * s1
}
