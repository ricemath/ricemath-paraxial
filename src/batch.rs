//! Slice APIs with scalar lane results. No allocation; at most 64 lanes per chunk.

use core::fmt;

use crate::{Error, Float};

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
        match self {
            Self::LengthMismatch {
                name,
                expected,
                actual,
            } => write!(f, "length of {name}: expected {expected}, got {actual}"),
        }
    }
}

impl core::error::Error for BatchError {}

/// Rayleigh ranges for independent beam inputs, in scalar argument order.
///
/// # Usage
/// All slices must have the same length. Lengths are checked before any output write.
/// Radii and vacuum wavelengths share one length unit; indices are dimensionless.
/// Each output lane is the exact result of [`crate::rayleigh_range`], including errors.
/// Empty slices succeed. A lane error does not stop other lanes.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for a wrong input length, without writing output.
/// Each lane stores the scalar [`Error`] for nonpositive or nonfinite inputs or overflow.
///
/// # Examples
/// ```
/// use ricemath_paraxial::{rayleigh_range, rayleigh_range_batch};
/// let mut out = [Ok(0.0_f64)];
/// rayleigh_range_batch(&[0.001], &[1e-6], &[1.0], &mut out)?;
/// assert_eq!(out[0].map(f64::to_bits), rayleigh_range(0.001, 1e-6, 1.0).map(f64::to_bits));
/// # Ok::<(), ricemath_paraxial::BatchError>(())
/// ```
///
/// # See also
/// [`crate::rayleigh_range`], [`divergence_half_angle_batch`], [`batch_kernel`].
pub fn rayleigh_range_batch<T: Float>(
    waist_radius: &[T],
    wavelength: &[T],
    index: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        waist_radius,
        wavelength,
        index,
        output,
        crate::rayleigh_range,
    )
}

/// Far-field half-angles for independent beam inputs, in radians.
///
/// # Usage
/// All slices must have the same length. Lengths are checked before any output write.
/// Radii and vacuum wavelengths share one length unit; indices are dimensionless.
/// Each output lane is the exact result of [`crate::divergence_half_angle`], including errors.
/// Empty slices succeed. A lane error does not stop other lanes.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for a wrong input length, without writing output.
/// Each lane stores the scalar [`Error`] for nonpositive or nonfinite inputs or overflow.
///
/// # Examples
/// ```
/// use ricemath_paraxial::{divergence_half_angle, divergence_half_angle_batch};
/// let mut out = [Ok(0.0_f32)];
/// divergence_half_angle_batch(&[0.001], &[1e-6], &[1.0], &mut out)?;
/// assert_eq!(out[0].map(f32::to_bits), divergence_half_angle(0.001, 1e-6, 1.0).map(f32::to_bits));
/// # Ok::<(), ricemath_paraxial::BatchError>(())
/// ```
///
/// # See also
/// [`crate::divergence_half_angle`], [`rayleigh_range_batch`], [`batch_kernel`].
pub fn divergence_half_angle_batch<T: Float>(
    waist_radius: &[T],
    wavelength: &[T],
    index: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        waist_radius,
        wavelength,
        index,
        output,
        crate::divergence_half_angle,
    )
}

/// The active batch kernel name: `"scalar"`.
///
/// # Usage
/// Use this to report the kernel used by the batch functions.
/// # Errors
/// This function cannot fail.
/// # Examples
/// ```
/// assert_eq!(ricemath_paraxial::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`rayleigh_range_batch`], [`divergence_half_angle_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}
