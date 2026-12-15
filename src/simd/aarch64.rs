//! NEON arithmetic in scalar operation order, with scalar tails and lane checks.

use core::arch::aarch64::{
    vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
    vst1q_f32, vst1q_f64,
};

use crate::error::{check_positive, value};
use crate::{Error, Float, divergence_half_angle, rayleigh_range};

// Each temporary array holds exactly one vector. Conversion to the selected precision is exact:
// Float is sealed to f32 and f64, distinguished by MANTISSA_DIGITS.
macro_rules! lanes {
    ($name:ident, $t:ty, $n:literal, $load:ident, $store:ident, $splat:ident, $mul:ident, $div:ident) => {
            #[target_feature(enable = "neon")]
            unsafe fn $name<T: Float>(
            inputs: [&[T]; 3],
            output: &mut [Result<T, Error>],
            rayleigh: bool,
        ) {
            let [a, b, c] = inputs;
            let mut inputs = a.iter().zip(b).zip(c);
            let mut chunks = output.chunks_exact_mut($n);
            for chunk in chunks.by_ref() {
                let mut packed = [[0.0; $n]; 3];
                for (((a, b), c), ((pa, pb), pc)) in inputs.by_ref().take($n).zip({
                    let [pa, pb, pc] = &mut packed;
                    pa.iter_mut().zip(pb).zip(pc)
                }) {
                    *pa = <$t as Float>::from_f64(a.to_f64());
                    *pb = <$t as Float>::from_f64(b.to_f64());
                    *pc = <$t as Float>::from_f64(c.to_f64());
                }
                let [a, b, c] = packed;
                // SAFETY: each array holds a full vector; NEON loads need no alignment.
                let va = unsafe { $load(a.as_ptr()) };
                // SAFETY: b contains a full vector.
                let vb = unsafe { $load(b.as_ptr()) };
                // SAFETY: c contains a full vector.
                let vc = unsafe { $load(c.as_ptr()) };
                let k = $mul($splat(<$t as Float>::PI), vc);
                let kw = $mul(k, va);
                let result = if rayleigh {
                    $mul(kw, $div(va, vb))
                } else {
                    $div(vb, kw)
                };
                let mut values = [0.0; $n];
                // SAFETY: values has room for one full vector, with no alignment need.
                unsafe { $store(values.as_mut_ptr(), result) };
                for ((((slot, result), a), b), c) in
                    chunk.iter_mut().zip(values).zip(a).zip(b).zip(c)
                {
                    *slot = check_positive("waist_radius", a)
                        .and_then(|()| check_positive("wavelength", b))
                        .and_then(|()| check_positive("index", c))
                        .and_then(|()| value(T::from_f64(result.to_f64())));
                }
            }
            let lane = if rayleigh {
                rayleigh_range
            } else {
                divergence_half_angle
            };
            for (slot, ((a, b), c)) in chunks.into_remainder().iter_mut().zip(inputs) {
                *slot = lane(*a, *b, *c);
            }
        }
    };
}

lanes!(
    wide,
    f64,
    2,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vmulq_f64,
    vdivq_f64
);
lanes!(
    narrow,
    f32,
    4,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vmulq_f32,
    vdivq_f32
);

pub(super) fn run<T: Float>(inputs: [&[T]; 3], output: &mut [Result<T, Error>], rayleigh: bool) {
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: NEON is part of every ARM64 target. The caller checked all slice lengths.
        unsafe { wide(inputs, output, rayleigh) };
    } else {
        // SAFETY: NEON is part of every ARM64 target. The caller checked all slice lengths.
        unsafe { narrow(inputs, output, rayleigh) };
    }
}
