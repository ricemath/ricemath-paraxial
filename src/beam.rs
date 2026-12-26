//! The q law of a Gaussian beam through a system: the transform of the beam parameter `q` by a
//! ray transfer matrix, and the waist after a system.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn transform_q<T: Float>(m: RayMatrix<T>, q: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn waist_after_system<T: Float>(m: RayMatrix<T>, waist: Waist<T>, wavelength: T, index_in: T, index_out: T) -> Result<Waist<T>, Error>
//! ```
//!
//! Model: `q = z + i zR` with `z` the coordinate of the plane relative to the waist and
//! `zR = pi n w0^2 / lambda0` in the medium of index `n` (`wavelength` is the vacuum
//! wavelength). The matrix is the non-reduced matrix of the crate (`crate::types`), so the
//! q law is `q' = (A q + B) / (C q + D)` also when the index changes. `waist_after_system`
//! takes the input waist (its `position` relative to the input plane, negative when the waist
//! lies before the plane), forms `q1 = -position + i zR1`, applies the q law and gives the
//! output waist: radius `sqrt(lambda0 Im(q2) / (pi n_out))`, position `-Re(q2)` relative to
//! the output plane.
//!
//! Inputs, checked first in the order of the arguments: `m` each element finite
//! (`crate::error::check_matrix`, name `"m"`); `q` both parts finite and `q.im > 0`, else
//! `Error::InvalidInput` `"q"`; `waist` radius finite and greater than 0 and position finite,
//! else `"waist"`; `wavelength`, `index_in`, `index_out` finite and greater than 0
//! (`check_positive`). `C q + D = 0` gives `Error::NoValue`; `Im(q2) <= 0` (a matrix with a
//! negative determinant) gives `Error::NoValue`; a result with a part that is not finite gives
//! `Error::NoValue` (`crate::error::fields`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Write one private helper for the q law:
//!
//! ```text
//! nr = m.a * q.re + m.b;  ni = m.a * q.im;  dr = m.c * q.re + m.d;  di = m.c * q.im
//! if dr == 0 and di == 0: NoValue
//! Smith's division (nr + i ni) / (dr + i di):
//!   if |dr| >= |di|: r = di / dr; t = dr + di * r; re = (nr + ni * r) / t; im = (ni - nr * r) / t
//!   else:            r = dr / di; t = dr * r + di; re = (nr * r + ni) / t; im = (ni * r - nr) / t
//! waist_after_system:
//!   zr1 = ((T::PI * index_in) * w0) * (w0 / wavelength);  q2 = law(m, (-position, zr1))
//!   radius = (wavelength / (T::PI * index_out)).sqrt() * q2.im.sqrt();  position = -q2.re
//! ```
//!
//! The textbook division `(nr dr + ni di) / (dr^2 + di^2)` overflows in `f32` for the fixture
//! rows with `q = 1e20 + 1e20 i`.

pub use crate::beam_u::*;
use crate::error::{Error, check_matrix, check_positive, fields, invalid, no_value};
use crate::float::Float;
pub use crate::q_group_u::{
    mode_overlap_propagate, mode_overlap_u, transform_q_propagate, transform_q_u,
};
use crate::types::{Complex, RayMatrix, Waist};

// `(A q + B) / (C q + D)` by Smith's division, in the operation order of the module doc.
fn q_law<T: Float>(m: RayMatrix<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    let nr = m.a * q.re + m.b;
    let ni = m.a * q.im;
    let dr = m.c * q.re + m.d;
    let di = m.c * q.im;
    if dr.abs() <= T::ZERO && di.abs() <= T::ZERO {
        return Err(no_value("C q + D is zero"));
    }
    let (re, im) = if dr.abs() >= di.abs() {
        let r = di / dr;
        let t = dr + di * r;
        ((nr + ni * r) / t, (ni - nr * r) / t)
    } else {
        let r = dr / di;
        let t = dr * r + di;
        ((nr * r + ni) / t, (ni * r - nr) / t)
    };
    fields(&[re, im])?;
    Ok(Complex::new(re, im))
}

/// Finds the complex number describing a Gaussian beam after an optical system.
/// Use it to propagate beam width and wavefront curvature together.
///
/// The beam parameter after a ray transfer matrix: `q' = (A q + B) / (C q + D)`.
///
/// # Usage
/// Propagate a known `q = z + i zR`; use [`crate::waist_after_system`] for a known waist.
/// Matrix elements must be finite; both parts of `q` must be finite with `q.im > 0`.
/// Use the crate's non-reduced matrix: `A, D` are dimensionless, `B` is length,
/// `C` inverse length, and `q` length, all in one unit. `z` is plane minus waist
/// position, not the waist position. Smith's division avoids squared norms that
/// can overflow in `f32`; use `f64` when more precision is needed.
///
/// # Errors
/// [`Error::InvalidInput`] for a nonfinite element of `m`, a nonfinite part of `q`,
/// or `q.im <= 0`. [`Error::NoValue`] for `C q + D = 0` or a nonfinite output part.
/// This function does not reject a finite output with nonpositive imaginary part.
///
/// # Examples
/// ```
/// use ricemath_paraxial::{transform_q, propagation, Complex};
/// let q = Complex::new(0.25_f64, 1.0); // metres
/// let out = transform_q(propagation(0.5).unwrap(), q).unwrap();
/// assert_eq!(out.re.to_bits(), 0.75_f64.to_bits());
/// assert_eq!(out.im.to_bits(), q.im.to_bits());
/// ```
///
/// # See also
/// [`crate::waist_after_system`] returns a waist; [`crate::system_matrix`] builds a system.
///
/// # References
/// Method: `docs/methods/beam.md#transform_q` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) on English Wikipedia.
pub fn transform_q<T: Float>(m: RayMatrix<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    check_matrix("m", m)?;
    if !(q.re.is_finite() && q.im.is_finite()) {
        return Err(invalid("q", "both parts must be finite"));
    }
    if q.im <= T::ZERO {
        return Err(invalid("q", "the imaginary part must be greater than 0"));
    }
    q_law(m, q)
}

/// Finds a Gaussian beam's narrowest radius and location after an optical system.
/// Use it to predict the focus made by lenses or mirrors.
///
/// The waist after a system, from the input waist and the q law.
///
/// # Usage
/// Find the output waist from an input waist; use [`transform_q`] for a known `q`.
/// All matrix elements must be finite. `waist.radius`, vacuum `wavelength`,
/// `index_in`, and `index_out` must be finite and positive; `waist.position` finite.
/// Lengths share one unit; indices are dimensionless. Use non-reduced matrices.
/// Input position is waist minus input plane (negative before it); output position
/// is relative to the output plane. Do not substitute wavelength in the medium.
///
/// # Errors
/// [`Error::InvalidInput`] for a nonfinite `m` element, nonpositive or nonfinite
/// waist radius, nonfinite position, or nonpositive or nonfinite wavelength or index.
/// [`Error::NoValue`] for a zero q-law denominator, nonfinite transformed q,
/// nonpositive output imaginary part, or a nonfinite output waist field.
///
/// # Examples
/// ```
/// use ricemath_paraxial::{waist_after_system, propagation, Waist};
/// let out = waist_after_system(propagation(0.5_f64).unwrap(),
///     Waist::new(0.001, 0.0), 1e-6, 1.0, 1.0).unwrap(); // metres
/// assert!((out.radius - 0.001).abs() <= 16.0 * f64::EPSILON * 0.001);
/// assert_eq!(out.position.to_bits(), (-0.5_f64).to_bits());
/// ```
///
/// # See also
/// [`transform_q`] propagates q; [`crate::waist_from_beam`] recovers a waist at one plane.
///
/// # References
/// Method: `docs/methods/beam.md#waist_after_system` (kind: algorithm).
/// Source not complete yet: no source was read and no full derivation yet.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn waist_after_system<T: Float>(
    m: RayMatrix<T>,
    waist: Waist<T>,
    wavelength: T,
    index_in: T,
    index_out: T,
) -> Result<Waist<T>, Error> {
    check_matrix("m", m)?;
    if !(waist.radius.is_finite() && waist.radius > T::ZERO) {
        return Err(invalid(
            "waist",
            "the radius must be finite and greater than 0",
        ));
    }
    if !waist.position.is_finite() {
        return Err(invalid("waist", "the position must be finite"));
    }
    check_positive("wavelength", wavelength)?;
    check_positive("index_in", index_in)?;
    check_positive("index_out", index_out)?;
    let w0 = waist.radius;
    let zr1 = ((T::PI * index_in) * w0) * (w0 / wavelength);
    let q2 = q_law(m, Complex::new(-waist.position, zr1))?;
    if q2.im <= T::ZERO {
        return Err(no_value("the output q has no positive imaginary part"));
    }
    let radius = (wavelength / (T::PI * index_out)).sqrt() * q2.im.sqrt();
    let position = -q2.re;
    fields(&[radius, position])?;
    Ok(Waist::new(radius, position))
}
/// Finds the fraction of power coupled between two coaxial fundamental Gaussian beams.
/// Use it to compare beam sizes and wavefront curvatures at one plane.
///
/// TEM00 power coupling of two coaxial Gaussian beams at one plane.
/// # Usage
/// Use `q = z + i zR` in the same medium, wavelength and length unit.
/// Finite parts, positive imaginary parts. Scaled norm; tiny coupling may underflow.
/// # Errors
/// [`Error::InvalidInput`] for invalid `q1`/`q2`; [`Error::NoValue`] for overflow.
/// # Examples
/// ```
/// use ricemath_paraxial::{beam::mode_overlap, Complex};
/// let q = Complex::new(0.0_f64, 1.0);
/// assert!((mode_overlap(q, q).unwrap() - 1.0).abs() < 1e-15);
/// ```
/// # See also
/// [`transform_q`], [`mode_matching_distances`].
///
/// # References
/// Method: `docs/methods/beam.md#mode_overlap` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn mode_overlap<T: Float>(q1: Complex<T>, q2: Complex<T>) -> Result<T, Error> {
    for (name, q) in [("q1", q1), ("q2", q2)] {
        if !q.re.is_finite() || !q.im.is_finite() || q.im <= T::ZERO {
            return Err(invalid(
                name,
                "finite parts and positive imaginary part required",
            ));
        }
    }
    let difference = q1.re - q2.re;
    let (difference, im1, im2) = if difference.is_finite() {
        (difference, q1.im, q2.im)
    } else {
        let half = T::HALF;
        (q1.re * half - q2.re * half, q1.im * half, q2.im * half)
    };
    let scale = difference.abs().max(im1).max(im2);
    let (x, a, b) = (difference / scale, im1 / scale, im2 / scale);
    let norm = Float::hypot(x, a + b);
    let result = (T::TWO * a / norm) * (T::TWO * b / norm);
    fields(&[result])?;
    Ok(result.min(T::ONE))
}
/// Finds thin-lens placements that connect two specified Gaussian beam waists.
/// Use it to match an input beam to a target beam.
///
/// Thin-lens distances between two specified Gaussian waists.
/// # Usage
/// Finite positive inputs; common length unit, vacuum wavelength. For `f0 = pi n w1 w2 / wavelength`, `X = sqrt((f-f0)(f+f0))`,
/// returns `(f+(w1/w2)X, f+(w2/w1)X)`: waist to lens and lens to waist.
/// The other solution is `(2f-d1, 2f-d2)`, possibly with negative distances.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] for `f<f0` or overflow.
/// # Examples
/// ```
/// use ricemath_paraxial::beam::mode_matching_distances;
/// let (d1, d2) = mode_matching_distances(0.001_f64, 0.001, 4.0, 1e-6, 1.0).unwrap();
/// assert!((d1-d2).abs() < 1e-14);
/// ```
/// # See also
/// [`waist_after_system`], [`mode_overlap`].
///
/// # References
/// Method: `docs/methods/beam.md#mode_matching_distances` (kind: algorithm).
/// Source not complete yet: no source was read and no full derivation yet.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn mode_matching_distances<T: Float>(
    waist_in: T,
    waist_out: T,
    focal_length: T,
    wavelength: T,
    index: T,
) -> Result<(T, T), Error> {
    check_positive("waist_in", waist_in)?;
    check_positive("waist_out", waist_out)?;
    check_positive("focal_length", focal_length)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let f0 = ((T::PI * index) * waist_in) * (waist_out / wavelength);
    fields(&[f0])?;
    if focal_length < f0 {
        return Err(no_value("focal length is below the matching threshold"));
    }
    let x = (focal_length - f0).sqrt() * focal_length.sqrt() * (T::ONE + f0 / focal_length).sqrt();
    let d1 = focal_length + (waist_in / waist_out) * x;
    let d2 = focal_length + (waist_out / waist_in) * x;
    fields(&[d1, d2])?;
    Ok((d1, d2))
}
