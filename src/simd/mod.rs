//! Runtime selection; `no_std` always uses the scalar kernels.

use crate::{Error, Float};

#[cfg(target_arch = "x86_64")]
mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
            && std::env::var_os("RICEMATH_PARAXIAL_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}

pub(crate) fn run<T: Float>(
    inputs: [&[T]; 3],
    output: &mut [Result<T, Error>],
    rayleigh: bool,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    if available() {
        // SAFETY: AVX2 was detected. The caller checked all slice lengths.
        unsafe { x86_64::run(inputs, output, rayleigh) };
        return true;
    }
    let _ = (inputs, output, rayleigh);
    false
}
