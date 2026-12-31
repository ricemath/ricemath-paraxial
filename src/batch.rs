//! Slice APIs with scalar lane results. No allocation; at most 64 lanes per chunk.
//! Radii and vacuum wavelengths share one unit; indices are dimensionless.

use core::fmt;

use crate::{Error, Float, divergence_half_angle, rayleigh_range};

mod kernel;

/// A batch shape error. Lane domain errors are stored in the output slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice has a different length from the output slice.
    LengthMismatch {
        /// The first mismatched input, in scalar argument order.
        name: &'static str,
        /// The output length required of every input.
        expected: usize,
        /// The actual length of this input.
        actual: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch {
            name,
            expected,
            actual,
        } = self;
        write!(f, "length of {name}: expected {expected}, got {actual}")
    }
}

impl core::error::Error for BatchError {}

/// Finds the propagation distance scale for many independent Gaussian beams.
/// Use it to evaluate arrays of beam inputs in one call.
///
/// Rayleigh ranges for independent beam inputs, in scalar argument order.
/// # Usage
/// Pass equal-length slices; empty slices succeed. Each lane has the bits and errors of [`crate::rayleigh_range`].
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for a wrong input length, without writing output.
/// # Examples
/// ```
/// ricemath_paraxial::rayleigh_range_batch(&[0.001_f64], &[1e-6], &[1.0], &mut [Ok(0.0)]).unwrap();
/// ```
/// # See also
/// [`crate::rayleigh_range`], [`divergence_half_angle_batch`], [`batch_kernel`].
///
/// # References
/// Same method and sources as `rayleigh_range`.
///
/// # Further reading
///
/// [Rayleigh range](https://en.wikipedia.org/wiki/Rayleigh_length) on English Wikipedia.
pub fn rayleigh_range_batch<T: Float>(
    waist_radius: &[T],
    wavelength: &[T],
    index: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let inputs = [waist_radius, wavelength, index];
    kernel::run(inputs, output, rayleigh_range, true)
}

/// Finds far-field spread angles for many independent Gaussian beams.
/// Use it to evaluate arrays of beam inputs in one call.
///
/// Far-field half-angles for independent beam inputs, in radians.
/// # Usage
/// Pass equal-length slices; empty slices succeed. Each lane has the bits and errors of [`crate::divergence_half_angle`].
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for a wrong input length, without writing output.
/// # Examples
/// ```
/// ricemath_paraxial::divergence_half_angle_batch(&[0.001_f32], &[1e-6], &[1.0], &mut [Ok(0.0)]).unwrap();
/// ```
/// # See also
/// [`crate::divergence_half_angle`], [`rayleigh_range_batch`], [`batch_kernel`].
///
/// # References
/// Same method and sources as `divergence_half_angle`.
///
/// # Further reading
///
/// [Beam divergence](https://en.wikipedia.org/wiki/Beam_divergence) on English Wikipedia.
pub fn divergence_half_angle_batch<T: Float>(
    waist_radius: &[T],
    wavelength: &[T],
    index: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let inputs = [waist_radius, wavelength, index];
    kernel::run(inputs, output, divergence_half_angle, false)
}

/// Reports which calculation engine the batch functions use.
/// Use it to identify the active scalar or vector implementation.
///
/// The active batch kernel name: `"scalar"`, `"avx2"` or `"neon"`.
/// # Usage
/// Use this to report the kernel used by the batch functions.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_paraxial::batch_kernel()));
/// ```
/// # See also
/// [`rayleigh_range_batch`], [`divergence_half_angle_batch`].
///
/// # References
/// Method: `docs/methods/batch.md#batch_kernel` (kind: definition).
///
/// # Further reading
///
/// [Vector processing](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) on English Wikipedia.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
