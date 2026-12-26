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

pub use crate::gaussian_u::{
    beam_radius_propagate, beam_radius_u, gouy_phase_propagate, gouy_phase_u,
    rayleigh_range_propagate, rayleigh_range_u, wavefront_curvature_propagate,
    wavefront_curvature_u,
};
pub use crate::gaussian_u2::{
    divergence_half_angle_m2_propagate, divergence_half_angle_m2_u,
    divergence_half_angle_propagate, divergence_half_angle_u, gouy_phase_hermite_gauss_propagate,
    gouy_phase_hermite_gauss_u, gouy_phase_laguerre_gauss_propagate, gouy_phase_laguerre_gauss_u,
    rayleigh_range_m2_propagate, rayleigh_range_m2_u, waist_from_beam_propagate, waist_from_beam_u,
};

/// Finds the distance over which a laser beam's radius grows by a factor of the square root of two from its narrowest point.
/// Use it to set the distance scale of an ideal Gaussian beam.
///
/// Returns the Rayleigh range `pi * index * waist_radius^2 / wavelength`.
///
/// # Usage
/// Find the propagation scale from a known waist; use [`waist_from_beam`] if the
/// waist is unknown. `waist_radius`, vacuum `wavelength`, and dimensionless `index`
/// must be finite and positive. Radius, wavelength, and result share one length unit.
/// Use the intensity radius at `1/e^2`, not the diameter or wavelength in the medium.
///
/// # Errors
/// [`Error::InvalidInput`] for a nonfinite or nonpositive `waist_radius`,
/// `wavelength`, or `index`; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::rayleigh_range;
/// let zr = rayleigh_range(0.001_f64, 1e-6, 1.0).unwrap(); // metres
/// assert!((zr - core::f64::consts::PI).abs() <= 16.0 * f64::EPSILON * zr);
/// ```
///
/// # See also
/// [`beam_radius`] gives radius at z; [`divergence_half_angle`] gives far-field divergence.
///
/// # References
/// Method: `docs/methods/gaussian.md#rayleigh_range` (kind: definition).
///
/// # Further reading
///
/// [Rayleigh range](https://en.wikipedia.org/wiki/Rayleigh_length) on English Wikipedia.
pub fn rayleigh_range<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error> {
    check_positive("waist_radius", waist_radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let k = T::PI * index;
    value((k * waist_radius) * (waist_radius / wavelength))
}

/// Finds the width of a Gaussian beam at a chosen distance from its narrowest point.
/// Use it to size an opening or an optical element.
///
/// Returns the intensity radius `waist_radius * sqrt(1 + (z / rayleigh_range)^2)`.
///
/// # Usage
/// Find a beam's intensity radius at `z`; use [`waist_from_beam`] to recover its waist.
/// `waist_radius` and `rayleigh_range` must be finite and positive; `z` finite.
/// All inputs and the result share one length unit; `z` is measured from the waist,
/// positive along propagation. The radius is at `1/e^2` intensity, not a diameter.
/// The hypot form avoids squaring `z / rayleigh_range`, which can overflow in `f32`;
/// choose `f64` when more precision or range is needed.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `waist_radius` or
/// `rayleigh_range`, or nonfinite `z`; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam_radius;
/// let w = beam_radius(0.001_f64, 1.0, 0.0).unwrap(); // at the waist, metres
/// assert_eq!(w.to_bits(), 0.001_f64.to_bits());
/// ```
///
/// # See also
/// [`rayleigh_range`] computes the propagation scale; [`wavefront_curvature`] gives curvature.
///
/// # References
/// Method: `docs/methods/gaussian.md#beam_radius` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn beam_radius<T: Float>(waist_radius: T, rayleigh_range: T, z: T) -> Result<T, Error> {
    check_positive("waist_radius", waist_radius)?;
    check_positive("rayleigh_range", rayleigh_range)?;
    check_finite("z", z)?;
    value(waist_radius * Float::hypot(T::ONE, z / rayleigh_range))
}

/// Finds how strongly a Gaussian beam's wavefront bends at a chosen plane.
/// Use it when a calculation needs inverse radius rather than radius.
///
/// Returns wavefront curvature `z / (z^2 + rayleigh_range^2)`, zero at the waist.
///
/// # Usage
/// Find inverse wavefront radius at a plane; use [`beam_radius`] for the spot size.
/// `rayleigh_range` must be finite and positive and `z` finite, in one length unit.
/// The result is inverse length, not `R`: zero at the waist and positive after it.
/// A hypot form avoids squared lengths that can overflow or underflow in `f32`;
/// choose `f64` when more precision or range is needed.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `rayleigh_range`, or
/// nonfinite `z`; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::wavefront_curvature;
/// let c = wavefront_curvature(1.0_f64, 0.0).unwrap(); // at the waist, inverse metres
/// assert_eq!(c.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
/// [`beam_radius`] gives spot size; [`waist_from_beam`] inverts radius and curvature.
///
/// # References
/// Method: `docs/methods/gaussian.md#wavefront_curvature` (kind: derived).
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn wavefront_curvature<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error> {
    check_positive("rayleigh_range", rayleigh_range)?;
    check_finite("z", z)?;
    let h = Float::hypot(z, rayleigh_range);
    value((z / h) / h)
}

/// Finds the extra phase a focused Gaussian beam gains relative to a plane wave.
/// Use it to track phase through the beam's narrowest region.
///
/// Returns the Gouy phase `atan(z / rayleigh_range)` in radians.
///
/// # Usage
/// Find the phase relative to a beam's waist; use [`crate::gouy_phase_one_pass`]
/// for the phase across a two-mirror cavity. `rayleigh_range` must be finite and
/// positive; `z` finite, measured from the waist along propagation in the same length
/// unit. The result is in radians, not degrees; negative z gives negative phase.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `rayleigh_range`, or
/// nonfinite `z`; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gouy_phase;
/// let phase = gouy_phase(1.0_f64, 1.0).unwrap(); // one Rayleigh range after the waist
/// assert!((phase - core::f64::consts::FRAC_PI_4).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`crate::gouy_phase_one_pass`] gives cavity phase; [`rayleigh_range`] computes the scale.
///
/// # References
/// Method: `docs/methods/gaussian.md#gouy_phase` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error> {
    check_positive("rayleigh_range", rayleigh_range)?;
    check_finite("z", z)?;
    value(Float::atan2(z, rayleigh_range))
}

/// Finds the angle between the beam axis and the beam's edge far from its narrowest point.
/// Use it to estimate the spread of an ideal Gaussian beam.
///
/// Returns the far-field half-angle `wavelength / (pi * index * waist_radius)`.
///
/// # Usage
/// Find the paraxial far-field half-angle; use [`beam_radius`] for a finite plane.
/// `waist_radius`, vacuum `wavelength`, and dimensionless `index` must be finite
/// and positive. Radius and wavelength share one length unit; the angle is radians.
/// Use the `1/e^2` intensity radius, not diameter; this is a half-angle, and the
/// paraxial model is valid only when the angle is small.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `waist_radius`,
/// `wavelength`, or `index`; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::divergence_half_angle;
/// let angle = divergence_half_angle(0.001_f64, 1e-6, 1.0).unwrap(); // metres
/// let expected = 0.001 / core::f64::consts::PI;
/// assert!((angle - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
/// [`beam_radius`] gives radius at z; [`rayleigh_range`] gives the propagation scale.
///
/// # References
/// Method: `docs/methods/gaussian.md#divergence_half_angle` (kind: derived).
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Beam divergence](https://en.wikipedia.org/wiki/Beam_divergence) on English Wikipedia.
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

/// Finds a Gaussian beam's narrowest radius and its location from a known beam width and wavefront bend.
/// Use it when the beam is known at a measurement plane.
///
/// Recovers the waist using `1/q = curvature - i * wavelength / (pi * index * beam_radius^2)`.
///
/// # Usage
/// Recover a waist from radius and curvature at one plane; use
/// [`crate::waist_after_system`] to propagate an already known waist through optics.
/// `beam_radius`, vacuum `wavelength`, and dimensionless `index` must be finite and
/// positive; `curvature` finite. Radii, wavelength, and position share one length unit;
/// curvature is inverse length (`1/R`, zero for a flat wavefront), not radius.
/// Position is waist minus measurement plane, negative for an upstream waist.
/// The hypot form avoids squared curvatures overflowing in `f32` or `f64`.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `beam_radius`, `wavelength`,
/// or `index`, or nonfinite `curvature`; [`Error::NoValue`] for a nonfinite waist field.
///
/// # Examples
/// ```
/// use ricemath_paraxial::waist_from_beam;
/// let waist = waist_from_beam(0.001_f64, 0.0, 1e-6, 1.0).unwrap(); // metres
/// assert!((waist.radius - 0.001).abs() <= 16.0 * f64::EPSILON * 0.001);
/// assert!(waist.position.abs() <= f64::EPSILON);
/// ```
///
/// # See also
/// [`beam_radius`] and [`wavefront_curvature`] compute the forward relations;
/// [`crate::waist_after_system`] propagates a waist.
///
/// # References
/// Method: `docs/methods/gaussian.md#waist_from_beam` (kind: derived).
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) on English Wikipedia.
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
    let h = Float::hypot(curvature, b);
    let zq = (curvature / h) / h;
    let zr = (b / h) / h;
    let radius = (wavelength / k).sqrt() * zr.sqrt();
    let position = -zq;
    fields(&[radius, position])?;
    Ok(Waist::new(radius, position))
}

/// Finds the distance scale of an embedded Gaussian beam with a given beam quality factor.
/// Use it to include measured beam quality in a width calculation.
///
/// Returns the embedded Gaussian Rayleigh range `pi * index * waist_radius^2 / (m2 * wavelength)`.
///
/// # Usage
/// Find the propagation scale of an M² beam from its waist intensity radius at
/// `1/e^2` and vacuum wavelength. Use [`rayleigh_range`] for a fundamental beam.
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
///
/// # See also
/// [`divergence_half_angle_m2`] gives the corresponding far-field divergence;
/// [`beam_radius`] computes the radius using this propagation scale.
///
/// # References
/// Method: `docs/methods/gaussian.md#rayleigh_range_m2` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Beam quality](https://en.wikipedia.org/wiki/M_squared) on English Wikipedia.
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

/// Finds the far-field spread angle of a beam with a given beam quality factor.
/// Use it to include measured beam quality in a divergence estimate.
///
/// Returns the paraxial half-angle `m2 * wavelength / (pi * index * waist_radius)`.
///
/// # Usage
/// Estimate far-field divergence from an M² beam's waist intensity radius at
/// `1/e^2` and vacuum wavelength. Use this relation only when the angle is small.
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
///
/// # See also
/// [`rayleigh_range_m2`] gives the propagation scale;
/// [`divergence_half_angle`] handles a fundamental Gaussian beam.
///
/// # References
/// Method: `docs/methods/gaussian.md#divergence_half_angle_m2` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Beam quality](https://en.wikipedia.org/wiki/M_squared) on English Wikipedia.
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

/// Finds the extra focusing phase for a Gaussian mode indexed along two transverse directions.
/// Use it to track the phase of a Hermite-Gauss mode.
///
/// Returns the Hermite-Gauss Gouy phase `(m + n + 1) * atan2(z, rayleigh_range)`.
///
/// # Usage
/// Find the Gouy phase for transverse mode orders `m` and `n`, with `z` measured
/// from the waist and positive along propagation. Use [`gouy_phase`] for order zero.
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
///
/// # See also
/// [`gouy_phase_laguerre_gauss`] gives the phase for radial and azimuthal orders;
/// [`rayleigh_range`] computes the fundamental beam's propagation scale.
///
/// # References
/// Method: `docs/methods/gaussian.md#gouy_phase_hermite_gauss` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Hermite-Gaussian modes](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn gouy_phase_hermite_gauss<T: Float>(
    rayleigh_range: T,
    z: T,
    m: u32,
    n: u32,
) -> Result<T, Error> {
    let phase = gouy_phase(rayleigh_range, z)?;
    value(T::from_f64(f64::from(m) + f64::from(n) + 1.0) * phase)
}

/// Finds the extra focusing phase for a Gaussian mode indexed by radial and angular order.
/// Use it to track the phase of a Laguerre-Gauss mode.
///
/// Returns the Laguerre-Gauss Gouy phase `(2 * p + |l| + 1) * atan2(z, rayleigh_range)`.
///
/// # Usage
/// Find the Gouy phase for radial order `p` and signed azimuthal order `l`, with
/// `z` measured from the waist and positive along propagation. The sign of `l`
/// does not affect this phase. Use [`gouy_phase`] when both orders are zero.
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
///
/// # See also
/// [`gouy_phase_hermite_gauss`] gives the phase for Cartesian transverse orders;
/// [`rayleigh_range`] computes the fundamental beam's propagation scale.
///
/// # References
/// Method: `docs/methods/gaussian.md#gouy_phase_laguerre_gauss` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Laguerre-Gaussian modes](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn gouy_phase_laguerre_gauss<T: Float>(
    rayleigh_range: T,
    z: T,
    p: u32,
    l: i32,
) -> Result<T, Error> {
    let phase = gouy_phase(rayleigh_range, z)?;
    value(T::from_f64(2.0 * f64::from(p) + f64::from(l.unsigned_abs()) + 1.0) * phase)
}
