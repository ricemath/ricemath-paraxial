//! The Gaussian beam of one waist: the Rayleigh range, the beam radius, the curvature of the
//! wavefront, the Gouy phase, the far-field half-angle, and the waist from the beam at a plane.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_range<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
//! pub fn beam_radius<T: Float>(waist_radius: T, rayleigh_range: T, z: T) -> Result<T, Error>
//! pub fn wavefront_curvature<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
//! pub fn gouy_phase<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
//! pub fn divergence_half_angle<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
//! pub fn waist_from_beam<T: Float>(beam_radius: T, curvature: T, wavelength: T, index: T) -> Result<Waist<T>, Error>
//! ```
//!
//! Model: the fundamental Gaussian beam in a medium of index `n`; `wavelength` is the vacuum
//! wavelength `lambda0`; radii are `1/e^2` intensity radii; `z` is the coordinate relative to the
//! waist along the beam. With `zR = pi n w0^2 / lambda0` and `q = z + i zR`:
//! `w(z) = w0 sqrt(1 + (z / zR)^2)`, the wavefront curvature `1 / R(z) = z / (z^2 + zR^2)` (0 at
//! the waist; positive after the waist), the Gouy phase `atan(z / zR)`, the paraxial far-field
//! half-angle `lambda0 / (pi n w0)` (only valid when it is small), and at a plane with the beam
//! radius `w` and the curvature `kappa`: `1 / q = kappa - i lambda0 / (pi n w^2)`; the waist
//! radius is `sqrt(lambda0 Im(q) / (pi n))` and its position (field `position` of
//! `crate::types::Waist`) is `-Re(q)`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`):
//! `waist_radius`, `wavelength`, `index`, `rayleigh_range`, `beam_radius` finite and greater
//! than 0 (`check_positive`); `z` and `curvature` finite (`check_finite`). A result that is not
//! finite gives `Error::NoValue` (`crate::error::value`; `crate::error::fields` for a waist).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::PI * index`:
//!
//! ```text
//! rayleigh_range:        (k * w0) * (w0 / wavelength)
//! beam_radius:           w0 * T::ONE.hypot(z / zr)
//! wavefront_curvature:   h = z.hypot(zr); (z / h) / h
//! gouy_phase:            z.atan2(zr)
//! divergence_half_angle: wavelength / (k * w0)
//! waist_from_beam:       b = (wavelength / (k * w)) / w;  h = curvature.hypot(b)
//!                        zq = (curvature / h) / h;  zr = (b / h) / h
//!                        radius = (wavelength / k).sqrt() * zr.sqrt();  position = -zq
//! ```
//!
//! The textbook forms fail the fixture bounds in `f32`: `sqrt(1 + (z / zR)^2)` overflows at
//! `z / zR = 1e20`; `z / (z^2 + zR^2)` overflows at `z = 1e25` and gives `0 / 0` at
//! `z = zR = 1e-25`; `kappa^2 + b^2` overflows at `kappa = 1e33` (and in `f64` at `1e293`).

use crate::error::{Error, check_finite, check_positive, fields, value};
use crate::float::Float;
use crate::types::Waist;

/// Returns the Rayleigh range `pi * index * waist_radius^2 / wavelength`.
///
/// Radius, vacuum wavelength and result use the same length unit; index is dimensionless.
/// All inputs must be finite and greater than zero, checked in argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
/// ```
/// let zr = ricemath_paraxial::gaussian::rayleigh_range(1.0_f64, 1.0, 1.0)?;
/// assert!((zr - core::f64::consts::PI).abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn rayleigh_range<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error> {
    check_positive("waist_radius", waist_radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let k = T::PI * index;
    value((k * waist_radius) * (waist_radius / wavelength))
}

/// Returns the intensity radius `waist_radius * sqrt(1 + (z / rayleigh_range)^2)`.
///
/// All inputs and the result use the same length unit. Radius and Rayleigh range must
/// be finite and positive; `z` must be finite. Inputs are checked in argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
/// ```
/// let w = ricemath_paraxial::gaussian::beam_radius(0.001_f64, 1.0, 0.0)?;
/// assert!((w - 0.001).abs() <= f64::EPSILON * 0.001);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn beam_radius<T: Float>(waist_radius: T, rayleigh_range: T, z: T) -> Result<T, Error> {
    check_positive("waist_radius", waist_radius)?;
    check_positive("rayleigh_range", rayleigh_range)?;
    check_finite("z", z)?;
    value(waist_radius * T::ONE.hypot(z / rayleigh_range))
}

/// Returns wavefront curvature `z / (z^2 + rayleigh_range^2)`, zero at the waist.
///
/// Inputs use the same length unit; the result is inverse length, positive after the
/// waist. Rayleigh range must be finite and positive; `z` must be finite.
/// Inputs are checked in argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
/// ```
/// let c = ricemath_paraxial::gaussian::wavefront_curvature(1.0_f64, 0.0)?;
/// assert_eq!(c.to_bits(), 0.0_f64.to_bits());
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn wavefront_curvature<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error> {
    check_positive("rayleigh_range", rayleigh_range)?;
    check_finite("z", z)?;
    let h = z.hypot(rayleigh_range);
    value((z / h) / h)
}

/// Returns the Gouy phase `atan(z / rayleigh_range)` in radians.
///
/// Inputs use the same length unit. Rayleigh range must be finite and positive;
/// `z` must be finite. Inputs are checked in argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
/// ```
/// let phase = ricemath_paraxial::gaussian::gouy_phase(1.0_f64, 1.0)?;
/// assert!((phase - core::f64::consts::FRAC_PI_4).abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn gouy_phase<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error> {
    check_positive("rayleigh_range", rayleigh_range)?;
    check_finite("z", z)?;
    value(z.atan2(rayleigh_range))
}

/// Returns the far-field half-angle `wavelength / (pi * index * waist_radius)`.
///
/// Radius and vacuum wavelength use the same length unit; index is dimensionless and
/// the result is in radians. The paraxial model requires a small angle. All inputs must
/// be finite and positive, checked in argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
/// ```
/// let angle = ricemath_paraxial::gaussian::divergence_half_angle(0.001_f64, 1e-6, 1.0)?;
/// assert!((angle - 0.001 / core::f64::consts::PI).abs() < 1e-18);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn divergence_half_angle<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<T, Error> {
    check_positive("waist_radius", waist_radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let k = T::PI * index;
    value(wavelength / (k * waist_radius))
}

/// Recovers the waist using `1/q = curvature - i * wavelength / (pi * index * beam_radius^2)`.
///
/// The radius is `sqrt(wavelength * Im(q) / (pi * index))`; position is `-Re(q)`.
/// Radii, vacuum wavelength and position use one length unit; curvature is inverse length
/// and index is dimensionless. Radius, wavelength and index must be finite and positive;
/// curvature must be finite. Inputs are checked in argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] if either
/// result field is nonfinite.
///
/// # Example
/// ```
/// let waist = ricemath_paraxial::gaussian::waist_from_beam(0.001_f64, 0.0, 1e-6, 1.0)?;
/// assert!((waist.radius - 0.001).abs() < 1e-18);
/// assert!(waist.position.abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn waist_from_beam<T: Float>(
    beam_radius: T,
    curvature: T,
    wavelength: T,
    index: T,
) -> Result<Waist<T>, Error> {
    check_positive("beam_radius", beam_radius)?;
    check_finite("curvature", curvature)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let k = T::PI * index;
    let b = (wavelength / (k * beam_radius)) / beam_radius;
    let h = curvature.hypot(b);
    let zq = (curvature / h) / h;
    let zr = (b / h) / h;
    let radius = (wavelength / k).sqrt() * zr.sqrt();
    let position = -zq;
    fields(&[radius, position])?;
    Ok(Waist::new(radius, position))
}

/// Returns the embedded Gaussian Rayleigh range `pi * index * waist_radius^2 / (m2 * wavelength)`.
///
/// Lengths use one unit; index and M² are dimensionless. The first three inputs must
/// be finite and positive; `m2` must be finite and at least one, checked last.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Examples
/// ```
/// let zr = ricemath_paraxial::gaussian::rayleigh_range_m2(1.0_f64, 1.0, 1.0, 2.0)?;
/// assert!((zr - core::f64::consts::FRAC_PI_2).abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn rayleigh_range_m2<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
    m2: T,
) -> Result<T, Error> {
    check_m2_inputs(waist_radius, wavelength, index, m2)?;
    let k = T::PI * index;
    value(((k * waist_radius) * (waist_radius / wavelength)) / m2)
}

/// Returns the paraxial half-angle `m2 * wavelength / (pi * index * waist_radius)`.
///
/// This small angle form gives radians; lengths use one unit. The first three inputs
/// must be finite and positive; `m2` must be finite and at least one, checked last.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Examples
/// ```
/// let angle = ricemath_paraxial::gaussian::divergence_half_angle_m2(1.0_f64, 1e-6, 1.0, 2.0)?;
/// assert!((angle - 2e-6 / core::f64::consts::PI).abs() < 1e-20);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn divergence_half_angle_m2<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
    m2: T,
) -> Result<T, Error> {
    check_m2_inputs(waist_radius, wavelength, index, m2)?;
    let k = T::PI * index;
    value((m2 * wavelength) / (k * waist_radius))
}

fn check_m2_inputs<T: Float>(waist_radius: T, wavelength: T, index: T, m2: T) -> Result<(), Error> {
    check_positive("waist_radius", waist_radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    check_finite("m2", m2)?;
    if m2 < T::ONE {
        return Err(crate::error::invalid("m2", "must be at least 1"));
    }
    Ok(())
}

/// Returns the Hermite-Gauss Gouy phase `(m + n + 1) * atan2(z, rayleigh_range)`.
///
/// The phase is in radians. Lengths use one unit; Rayleigh range must be finite and
/// positive, then `z` finite. Every `u32` order is supported without integer overflow.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid length, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Examples
/// ```
/// let phase = ricemath_paraxial::gaussian::gouy_phase_hermite_gauss(1.0_f64, 1.0, 1, 0)?;
/// assert!((phase - core::f64::consts::FRAC_PI_2).abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn gouy_phase_hermite_gauss<T: Float>(
    rayleigh_range: T,
    z: T,
    m: u32,
    n: u32,
) -> Result<T, Error> {
    let phase = gouy_phase(rayleigh_range, z)?;
    value(T::from_f64(f64::from(m) + f64::from(n) + 1.0) * phase)
}

/// Returns the Laguerre-Gauss Gouy phase `(2 * p + |l| + 1) * atan2(z, rayleigh_range)`.
///
/// The phase is in radians. Lengths use one unit; Rayleigh range must be finite and
/// positive, then `z` finite. Every order, including `l = i32::MIN`, is supported.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid length, or [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Examples
/// ```
/// let phase = ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss(1.0_f64, 1.0, 0, -1)?;
/// assert!((phase - core::f64::consts::FRAC_PI_2).abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
pub fn gouy_phase_laguerre_gauss<T: Float>(
    rayleigh_range: T,
    z: T,
    p: u32,
    l: i32,
) -> Result<T, Error> {
    let phase = gouy_phase(rayleigh_range, z)?;
    value(T::from_f64(2.0 * f64::from(p) + f64::from(l.unsigned_abs()) + 1.0) * phase)
}
