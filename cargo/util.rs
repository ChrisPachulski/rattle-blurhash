// Written by twins.pl from src/util.rt: change that one.
//! The arithmetic of colours. Floats may be NaN here, as in Rust.

use crate::lanes::{Lanes, all};
use crate::tables::{LINEAR_TO_SRGB, SRGB_TO_LINEAR};

/// linear 0.0-1.0 floating point to srgb 0-255 integer conversion.
pub fn linear_to_srgb(value: f32) -> u8 {
    let [out, ..] = linear_to_srgb_lanes(all(value));
    out
}

/// The same for eight at a time.
#[inline(always)]
pub fn linear_to_srgb_lanes(values: Lanes) -> [u8; 8] {
    let values = values.clamped();
    let mut out = [0u8; 8];
    for lane in 0..8 {
        let bits = values[lane].to_bits();
        let cell = ((bits.wrapping_sub(0x3900_0000) >> 16) as usize).min(1665);
        out[lane] = (LINEAR_TO_SRGB[cell].wrapping_add(bits % 65536) >> 16) as u8;
    }
    out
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

const PI: f32 = std::f32::consts::PI;
/// The double nearest to half pi, in two parts of 33 and 19 bits.
const HALF_PI_HIGH: f64 = 1.5707963267341256;
const HALF_PI_LOW: f64 = 6.077094383272197e-11;
/// 2^24 over half pi.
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
    let n = ((x * HALF_PI_INVERSE) as i32).wrapping_add(0x80_0000) >> 24;
    // As if fused, which compilers make it on every processor that can: each step but the last is exact,
    // since x is a 32-bit float, n is below 128, and each half of the constant leaves room for it.
    let x = x - f64::from(n) * HALF_PI_HIGH - f64::from(n) * HALF_PI_LOW;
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

/// The colour of a hash's fifth part: red, green and blue.
pub fn dc_decode(value: u32) -> [f32; 3] {
    [
        srgb_to_linear((value >> 16) as u8),
        srgb_to_linear((value >> 8) as u8),
        srgb_to_linear(value as u8),
    ]
}

pub fn dc_encode(color: [f32; 3]) -> u32 {
    let [red, green, blue] = color;
    linear_to_srgb(red) as u32 * 65536 + linear_to_srgb(green) as u32 * 256 + linear_to_srgb(blue) as u32
}

/// The maximum that a hash's second digit stands for.
pub fn maximum(quantised: u32) -> f32 {
    (quantised.min(1000) + 1) as f32 / 166.
}

/// The digit for the largest of these.
pub fn quantised_maximum(colors: &[[f32; 3]]) -> u32 {
    let mut largest = 0.0f32;
    for color in colors {
        let [red, green, blue] = *color;
        largest = largest.max(red.abs()).max(green.abs()).max(blue.abs());
    }
    (f32::floor(largest * 166. - 0.5).max(0.) as u32).min(82)
}

fn quantised(value: f32, maximum: f32) -> u32 {
    (f32::floor(sign_sqrt(value / maximum) * 9. + 9.5).max(0.) as u32).min(18)
}

pub fn ac_encode(color: [f32; 3], maximum: f32) -> u32 {
    let [red, green, blue] = color;
    quantised(red, maximum) * 361 + quantised(green, maximum) * 19 + quantised(blue, maximum)
}

pub fn ac_decode(value: u32, maximum: f32) -> [f32; 3] {
    let quant_r = f32::floor(value as f32 / (19. * 19.));
    let quant_g = f32::floor(value as f32 / 19.) % 19.;
    let quant_b = value as f32 % 19.;
    [
        sign_square((quant_r - 9.) / 9.) * maximum,
        sign_square((quant_g - 9.) / 9.) * maximum,
        sign_square((quant_b - 9.) / 9.) * maximum,
    ]
}

/// The cosine of pi times a component times a place, over the length of that side.
pub fn encoding_cosine(component: u32, place: u32, length: u32) -> f32 {
    cos(PI * component as f32 / length as f32 * place as f32)
}

/// The same as decoding rounds it.
pub fn decoding_cosine(component: u32, place: u32, length: u32) -> f32 {
    cos(place as f32 * (PI / length as f32) * component as f32)
}

pub fn scaled(sum: f32, is_first: bool, width: u32, height: u32) -> f32 {
    let normalisation = if is_first { 1. } else { 2. };
    sum * (normalisation / (width as u64 * height as u64) as f32)
}

pub fn product(a: f32, b: f32) -> f32 {
    a * b
}
