//! AVX2 arithmetic in scalar operation order, with scalar tails and lane checks.

use core::arch::x86_64::{
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd, _mm256_storeu_ps,
};

use crate::error::{check_positive, value};
use crate::{Error, Float, divergence_half_angle, rayleigh_range};

// Each temporary array holds exactly one vector. Conversion to the selected precision is exact:
// Float is sealed to f32 and f64, distinguished by MANTISSA_DIGITS.
macro_rules! lanes {
    ($name:ident, $t:ty, $n:literal, $load:ident, $store:ident, $splat:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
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
                // SAFETY: each array contains a full vector and unaligned loads are allowed.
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
                // SAFETY: values has room for one full vector, with no alignment requirement.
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
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
lanes!(
    narrow,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);

pub(super) unsafe fn run<T: Float>(
    inputs: [&[T]; 3],
    output: &mut [Result<T, Error>],
    rayleigh: bool,
) {
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: caller detected AVX2 and checked all slice lengths.
        unsafe { wide(inputs, output, rayleigh) };
    } else {
        // SAFETY: caller detected AVX2 and checked all slice lengths.
        unsafe { narrow(inputs, output, rayleigh) };
    }
}
