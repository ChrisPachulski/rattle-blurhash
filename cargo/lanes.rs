//! Eight floats at a time, as arrays that the compiler makes vectors of.

#[derive(Clone, Copy)]
pub struct Lanes([f32; 8]);

#[inline(always)]
pub fn all(value: f32) -> Lanes {
    Lanes([value; 8])
}

#[inline(always)]
pub fn lanes(values: [f32; 8]) -> Lanes {
    Lanes(values)
}

impl Lanes {
    #[inline(always)]
    pub fn times(self, other: Lanes) -> Lanes {
        let mut out = self.0;
        for i in 0..8 {
            out[i] *= other.0[i];
        }
        Lanes(out)
    }

    #[inline(always)]
    pub fn plus(self, other: Lanes) -> Lanes {
        let mut out = self.0;
        for i in 0..8 {
            out[i] += other.0[i];
        }
        Lanes(out)
    }

    #[inline(always)]
    pub fn values(self) -> [f32; 8] {
        self.0
    }

    /// The lights that become the same sRGB as these, and are from 2^-13, which is still 1, up to 1.0. What is
    /// not a number becomes the 128th above those.
    #[inline(always)]
    pub fn clamped(self) -> [f32; 8] {
        let mut out = self.0;
        for value in &mut out {
            *value = if *value > 0.000_122_070_312_5 { *value } else { 0.000_122_070_312_5 };
        }
        for value in &mut out {
            *value = if *value < 1.0 { *value } else { 1.0 };
        }
        for i in 0..8 {
            out[i] = if self.0[i].is_nan() { 1.007_812_5 } else { out[i] };
        }
        out
    }
}

/// The function, compiled once more for processors with AVX2, and run so on those. Both add and multiply
/// the same floats, and nothing is fused. Rattle compiles for such processors only, so it has no need of this.
macro_rules! widened {
    (fn $name:ident($($arg:ident: $ty:ty),* $(,)?) $(-> $out:ty)? $body:block) => {
        fn $name($($arg: $ty),*) $(-> $out)? {
            #[inline(always)]
            fn plain($($arg: $ty),*) $(-> $out)? $body

            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2")]
                fn wide($($arg: $ty),*) $(-> $out)? {
                    plain($($arg),*)
                }
                if is_x86_feature_detected!("avx2") {
                    // Safe: this processor has what `wide` needs.
                    return unsafe { wide($($arg),*) };
                }
            }
            plain($($arg),*)
        }
    };
}
pub(crate) use widened;
