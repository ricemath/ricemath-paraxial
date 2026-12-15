//! Bounded scalar lane execution, with all shape checks before writes.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    inputs: [&[T]; 3],
    output: &mut [Result<T, Error>],
    lane: fn(T, T, T) -> Result<T, Error>,
    rayleigh: bool,
) -> Result<(), BatchError> {
    let [waist_radius, wavelength, index] = inputs;
    for (name, input) in ["waist_radius", "wavelength", "index"]
        .into_iter()
        .zip(inputs)
    {
        let actual = input.len();
        if actual != output.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: output.len(),
                actual,
            });
        }
    }
    #[cfg(feature = "simd")]
    if crate::simd::run(inputs, output, rayleigh) {
        return Ok(());
    }
    let _ = rayleigh;
    let mut lanes = waist_radius.iter().zip(wavelength).zip(index);
    for out in output.chunks_mut(64) {
        let mut scratch = [Ok(T::ZERO); 64];
        for ((result, slot), ((a, b), c)) in scratch.iter_mut().zip(out).zip(lanes.by_ref()) {
            *result = lane(*a, *b, *c);
            *slot = *result;
        }
    }
    Ok(())
}
