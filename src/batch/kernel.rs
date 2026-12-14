//! Bounded scalar lane execution, with all shape checks before writes.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    waist_radius: &[T],
    wavelength: &[T],
    index: &[T],
    output: &mut [Result<T, Error>],
    lane: fn(T, T, T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (name, actual) in [
        ("waist_radius", waist_radius.len()),
        ("wavelength", wavelength.len()),
        ("index", index.len()),
    ] {
        if actual != output.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: output.len(),
                actual,
            });
        }
    }
    for (((a, b), c), out) in waist_radius
        .chunks(64)
        .zip(wavelength.chunks(64))
        .zip(index.chunks(64))
        .zip(output.chunks_mut(64))
    {
        let mut scratch = [Ok(T::ZERO); 64];
        for ((((a, b), c), result), slot) in a.iter().zip(b).zip(c).zip(scratch.iter_mut()).zip(out)
        {
            *result = lane(*a, *b, *c);
            *slot = *result;
        }
    }
    Ok(())
}
