//! Bounded scalar lane execution, with all shape checks before writes.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    inputs: [&[T]; 3],
    output: &mut [Result<T, Error>],
    lane: fn(T, T, T) -> Result<T, Error>,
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
    for (chunk, out) in output.chunks_mut(64).enumerate() {
        let mut scratch = [Ok(T::ZERO); 64];
        for (offset, result) in scratch[..out.len()].iter_mut().enumerate() {
            let i = chunk * 64 + offset;
            *result = lane(waist_radius[i], wavelength[i], index[i]);
        }
        out.copy_from_slice(&scratch[..out.len()]);
    }
    Ok(())
}
