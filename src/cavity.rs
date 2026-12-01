//! The two-mirror resonator: the g parameter, the waist of the fundamental mode and its
//! position, the spot radii on the mirrors, and the Gouy phase of one pass.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn g_parameter<T: Float>(length: T, curvature: T) -> Result<T, Error>
//! pub fn cavity_waist<T: Float>(length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Result<Waist<T>, Error>
//! pub fn mirror_spot_radii<T: Float>(length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Result<(T, T), Error>
//! pub fn gouy_phase_one_pass<T: Float>(length: T, curvature_1: T, curvature_2: T) -> Result<T, Error>
//! ```
//!
//! Model: two spherical mirrors at the distance `length` in a medium of index 1 (for another
//! medium the caller gives `lambda0 / n` as the wavelength). A curvature is `1 / R`, positive for
//! a concave mirror, 0 for a flat mirror. `g = 1 - L c`. The cavity is stable when
//! `0 < g1 g2 < 1` (strict: the edges give `Error::NoValue`), and also when `g1 = g2 = 0`
//! exactly (the symmetric confocal cavity, taken as the limit along `g1 = g2`:
//! `w0 = sqrt(lambda L / (2 pi))` at `L / 2`, both spot radii `sqrt(lambda L / pi)`, Gouy phase
//! `pi / 2`). Then
//! `w0^4 = (lambda L / pi)^2 g1 g2 (1 - g1 g2) / (g1 + g2 - 2 g1 g2)^2`, the waist lies at
//! `z1 = L g2 (1 - g1) / (g1 + g2 - 2 g1 g2)` from mirror 1 towards mirror 2 (field `position`
//! of `crate::types::Waist`; negative behind mirror 1), the spot radii are
//! `w1^4 = (lambda L / pi)^2 g2 / (g1 (1 - g1 g2))` and `w2` with 1 and 2 exchanged, and the
//! Gouy phase of one pass is `acos(+-sqrt(g1 g2))` in `[0, pi]`, with the sign of `g1`.
//!
//! Inputs, checked first in the order of the arguments: `length` and `wavelength` finite and
//! greater than 0 (`check_positive`); `curvature`, `curvature_1`, `curvature_2` finite
//! (`check_finite`). An unstable cavity gives `Error::NoValue`; a result that is not finite
//! gives `Error::NoValue` (`crate::error::value`, `crate::error::fields`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Write one private helper for the shared terms; never form
//! `1 - g1 g2` from `g1 g2` (it cancels for nearly flat mirrors):
//!
//! ```text
//! g_parameter:  T::ONE - length * curvature
//! helper:       u1 = length * c1; u2 = length * c2; g1 = 1 - u1; g2 = 1 - u2; p = g1 * g2
//!               s = u1 + u2; m = u1 * u2; q = s - m  (= 1 - g1 g2); den = s - (m + m)
//!               stable when p > 0 and q > 0, or g1 == 0 and g2 == 0 (confocal); else NoValue
//! confocal:     radius = (((wavelength * length) / T::PI) * T::HALF).sqrt(); position = length * T::HALF
//!               spots = ((wavelength * length) / T::PI).sqrt() (both); the Gouy phase needs no branch
//! cavity_waist: radius = (((wavelength * length) / T::PI) * ((p.sqrt() * q.sqrt()) / den.abs())).sqrt()
//!               position = (length * (g2 * u1)) / den
//! mirror_spot_radii: k = (wavelength * length) / T::PI
//!               (k * (g2 / (g1 * q)).sqrt()).sqrt(), (k * (g1 / (g2 * q)).sqrt()).sqrt()
//! gouy_phase_one_pass: s = p.sqrt(), negated when g1 < 0; q.sqrt().atan2(s)
//! ```
//!
//! The textbook forms fail the fixture bounds: with `c1 = c2 = 1e-9` and `L = 1` the term
//! `1 - g1 g2` loses half of the `f64` digits, and `acos(sqrt(g1 g2))` near 1 loses more.

use crate::error::{Error, check_finite, check_positive, fields, no_value, value};
use crate::float::Float;
use crate::types::Waist;

/// Shared terms of a two-mirror cavity, in the operation order of the module doc.
struct Terms<T> {
    /// `length * curvature_1`.
    u1: T,
    /// `1 - u1`.
    g1: T,
    /// `1 - u2`.
    g2: T,
    /// `g1 * g2`.
    p: T,
    /// `1 - g1 g2`, formed as `u1 + u2 - u1 u2`.
    q: T,
    /// `g1 + g2 - 2 g1 g2`, formed as `u1 + u2 - 2 u1 u2`.
    den: T,
    /// Exact `g1 == 0 && g2 == 0`: the symmetric confocal cavity.
    confocal: bool,
}

/// `u1`, `u2`, `g1`, `g2`, `p`, `q`, `den`, the stability check, and the confocal flag.
///
/// `q` is never formed as `1 - g1 * g2`.
fn terms<T: Float>(length: T, curvature_1: T, curvature_2: T) -> Result<Terms<T>, Error> {
    let u1 = length * curvature_1;
    let u2 = length * curvature_2;
    let g1 = T::ONE - u1;
    let g2 = T::ONE - u2;
    let p = g1 * g2;
    let s = u1 + u2;
    let m = u1 * u2;
    let q = s - m;
    let den = s - (m + m);
    // Exact zeros, both signs. `Float` has no equality operator.
    let confocal = g1.abs() <= T::ZERO && g2.abs() <= T::ZERO;
    if confocal || (p > T::ZERO && q > T::ZERO) {
        Ok(Terms {
            u1,
            g1,
            g2,
            p,
            q,
            den,
            confocal,
        })
    } else {
        Err(no_value("the cavity is not stable"))
    }
}

/// The cavity g parameter `1 - length * curvature` of one mirror.
///
/// `length` is the mirror separation and `curvature` is `1 / R`, in one length unit of
/// the caller (curvature uses the inverse unit). `g` is dimensionless. A positive
/// curvature is a concave mirror; 0 is a flat mirror. `length` must be finite and
/// greater than 0. `curvature` must be finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"length"` or `"curvature"`, checked in that order.
/// [`Error::NoValue`] when `1 - length * curvature` is not finite.
///
/// # Example
///
/// A mirror of radius 2 at distance 1 has `g = 1/2` exactly:
///
/// ```
/// let g = ricemath_paraxial::cavity::g_parameter(1.0_f64, 0.5).unwrap();
/// assert_eq!(g.to_bits(), 0.5_f64.to_bits());
/// ```
pub fn g_parameter<T: Float>(length: T, curvature: T) -> Result<T, Error> {
    check_positive("length", length)?;
    check_finite("curvature", curvature)?;
    value(T::ONE - length * curvature)
}

/// The waist radius and its distance from mirror 1 of a stable two-mirror cavity.
///
/// With `g = 1 - length * curvature` and `q = u1 + u2 - u1 u2` (that is `1 - g1 g2`,
/// not formed from `g1 * g2`),
/// `w0 = sqrt((wavelength * length / pi) * sqrt(g1 g2) * sqrt(q) / |den|)`,
/// `den = g1 + g2 - 2 g1 g2`, and the waist lies at
/// `length * g2 * u1 / den` from mirror 1 towards mirror 2 (negative when it lies
/// before mirror 1). The symmetric confocal cavity `g1 = g2 = 0` is the limit along
/// `g1 = g2`: `w0 = sqrt(wavelength * length / (2 pi))` at `length / 2`. Lengths use
/// one length unit of the caller. `length` and `wavelength` must be finite and greater
/// than 0; both curvatures must be finite. The cavity is stable when `0 < g1 g2 < 1`,
/// or when `g1 = g2 = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first failing argument, in signature order.
/// [`Error::NoValue`] when the cavity is not stable (the edges included) or a field
/// of the waist is not finite.
///
/// # Example
///
/// The symmetric confocal cavity of length 2 and wavelength `pi` has waist radius 1
/// at the centre, both exactly:
///
/// ```
/// let w = ricemath_paraxial::cavity::cavity_waist(
///     2.0_f64,
///     0.5,
///     0.5,
///     core::f64::consts::PI,
/// )
/// .unwrap();
/// assert_eq!(w.radius.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(w.position.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn cavity_waist<T: Float>(
    length: T,
    curvature_1: T,
    curvature_2: T,
    wavelength: T,
) -> Result<Waist<T>, Error> {
    check_positive("length", length)?;
    check_finite("curvature_1", curvature_1)?;
    check_finite("curvature_2", curvature_2)?;
    check_positive("wavelength", wavelength)?;
    let t = terms(length, curvature_1, curvature_2)?;
    let (radius, position) = if t.confocal {
        (
            (((wavelength * length) / T::PI) * T::HALF).sqrt(),
            length * T::HALF,
        )
    } else {
        (
            (((wavelength * length) / T::PI) * ((t.p.sqrt() * t.q.sqrt()) / t.den.abs())).sqrt(),
            (length * (t.g2 * t.u1)) / t.den,
        )
    };
    fields(&[radius, position])?;
    Ok(Waist::new(radius, position))
}

/// The spot radii `(w1, w2)` on the two mirrors of a stable two-mirror cavity.
///
/// `w1 = sqrt((wavelength * length / pi) * sqrt(g2 / (g1 q)))` and `w2` with the
/// mirrors exchanged, where `g = 1 - length * curvature` and
/// `q = u1 + u2 - u1 u2` (`1 - g1 g2`, not formed from `g1 * g2`). The symmetric
/// confocal cavity `g1 = g2 = 0` has both radii `sqrt(wavelength * length / pi)`.
/// Lengths use one length unit of the caller. The input rules are the same as for
/// [`cavity_waist`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first failing argument, in signature order.
/// [`Error::NoValue`] when the cavity is not stable (the edges included) or either
/// radius is not finite.
///
/// # Example
///
/// The symmetric confocal cavity of length 2 and wavelength `pi / 2` has both spot
/// radii exactly 1:
///
/// ```
/// let (w1, w2) = ricemath_paraxial::cavity::mirror_spot_radii(
///     2.0_f64,
///     0.5,
///     0.5,
///     core::f64::consts::PI / 2.0,
/// )
/// .unwrap();
/// assert_eq!(
///     (w1.to_bits(), w2.to_bits()),
///     (1.0_f64.to_bits(), 1.0_f64.to_bits())
/// );
/// ```
pub fn mirror_spot_radii<T: Float>(
    length: T,
    curvature_1: T,
    curvature_2: T,
    wavelength: T,
) -> Result<(T, T), Error> {
    check_positive("length", length)?;
    check_finite("curvature_1", curvature_1)?;
    check_finite("curvature_2", curvature_2)?;
    check_positive("wavelength", wavelength)?;
    let t = terms(length, curvature_1, curvature_2)?;
    let (spot_1, spot_2) = if t.confocal {
        let spot = ((wavelength * length) / T::PI).sqrt();
        (spot, spot)
    } else {
        let k = (wavelength * length) / T::PI;
        (
            (k * (t.g2 / (t.g1 * t.q)).sqrt()).sqrt(),
            (k * (t.g1 / (t.g2 * t.q)).sqrt()).sqrt(),
        )
    };
    fields(&[spot_1, spot_2])?;
    Ok((spot_1, spot_2))
}

/// The Gouy phase of one pass, in radians, in `[0, pi]`.
///
/// `atan2(sqrt(q), sign * sqrt(g1 g2))`, where `q = u1 + u2 - u1 u2`
/// (`1 - g1 g2`, not formed from `g1 * g2`), `g = 1 - length * curvature`, and
/// `sign` is `-1` when `g1 < 0` and `+1` otherwise. The symmetric confocal cavity
/// `g1 = g2 = 0` has phase `pi / 2`. The phase is dimensionless. `length` must be
/// finite and greater than 0; both curvatures must be finite. The cavity is stable
/// when `0 < g1 g2 < 1`, or when `g1 = g2 = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first failing argument, in signature order.
/// [`Error::NoValue`] when the cavity is not stable (the edges included) or the
/// phase is not finite.
///
/// # Example
///
/// The symmetric confocal cavity has one-pass Gouy phase `pi / 2` exactly:
///
/// ```
/// let phase = ricemath_paraxial::cavity::gouy_phase_one_pass(2.0_f64, 0.5, 0.5).unwrap();
/// assert_eq!(phase.to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
/// ```
pub fn gouy_phase_one_pass<T: Float>(
    length: T,
    curvature_1: T,
    curvature_2: T,
) -> Result<T, Error> {
    check_positive("length", length)?;
    check_finite("curvature_1", curvature_1)?;
    check_finite("curvature_2", curvature_2)?;
    let t = terms(length, curvature_1, curvature_2)?;
    let root = t.p.sqrt();
    let signed = if t.g1 < T::ZERO { -root } else { root };
    value(t.q.sqrt().atan2(signed))
}

/// The half trace `(A + D) / 2` of a stable round-trip matrix.
///
/// The caller supplies a matrix of determinant one, in the same medium at both
/// ends. Strict stability requires `|half trace| < 1` and nonzero `B`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"m"` for any nonfinite element.
/// [`Error::NoValue`] for an unstable matrix or `B = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{cavity::round_trip_stability, RayMatrix};
/// assert!(round_trip_stability(RayMatrix::new(0.0_f64, 1.0, -1.0, 0.0)).unwrap().abs() < 1e-15);
/// ```
pub fn round_trip_stability<T: Float>(m: crate::types::RayMatrix<T>) -> Result<T, Error> {
    crate::error::check_matrix("m", m)?;
    let trace = m.a * T::HALF + m.d * T::HALF;
    if trace.abs() >= T::ONE || m.b.abs() <= T::ZERO {
        return Err(no_value("the round-trip matrix has no stable mode"));
    }
    Ok(trace)
}

/// The self-consistent beam parameter `q` with `Im(1/q) < 0`.
///
/// For a determinant-one matrix, `1/q = (D-A)/(2B) - i sqrt(1-t²)/|B|`,
/// where `t = (A+D)/2`. The root uses `(1-t)(1+t)`. A scaled reciprocal
/// using `hypot` avoids squaring large or small quantities. The reference plane
/// is the start of the caller's round trip; `q` uses the caller's length unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"m"` for any nonfinite element.
/// [`Error::NoValue`] for instability, `B = 0`, nonfinite output or a
/// positive imaginary part that cannot be represented.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{cavity::round_trip_q, RayMatrix};
/// let q = round_trip_q(RayMatrix::new(0.0_f64, 2.0, -0.5, 0.0)).unwrap();
/// assert!((q.im - 2.0).abs() < 1e-14);
/// ```
pub fn round_trip_q<T: Float>(
    m: crate::types::RayMatrix<T>,
) -> Result<crate::types::Complex<T>, Error> {
    let t = round_trip_stability(m)?;
    let s = ((T::ONE - t) * (T::ONE + t)).sqrt();
    let h = m.d * T::HALF - m.a * T::HALF;
    let norm = h.hypot(s);
    let re = (m.b / norm) * (h / norm);
    let im = (m.b.abs() / norm) * (s / norm);
    fields(&[re, im])?;
    if im <= T::ZERO {
        return Err(no_value(
            "the mode has no representable positive imaginary part",
        ));
    }
    Ok(crate::types::Complex::new(re, im))
}

/// The round-trip Gouy phase in radians, in `[0, 2 pi)`.
///
/// For a determinant-one matrix, `theta = atan2(sqrt((1-t)(1+t)), t)`,
/// `t = (A+D)/2`. Return `theta` for positive `B`, `2 pi - theta` for negative
/// `B`. This branch equals twice the two-mirror one-pass phase.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"m"` for any nonfinite element.
/// [`Error::NoValue`] for an unstable matrix or `B = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{cavity::round_trip_gouy, RayMatrix};
/// let phase = round_trip_gouy(RayMatrix::new(0.0_f64, 1.0, -1.0, 0.0)).unwrap();
/// assert!((phase - core::f64::consts::FRAC_PI_2).abs() < 1e-14);
/// ```
pub fn round_trip_gouy<T: Float>(m: crate::types::RayMatrix<T>) -> Result<T, Error> {
    let t = round_trip_stability(m)?;
    let phase = ((T::ONE - t) * (T::ONE + t)).sqrt().atan2(t);
    Ok(if m.b > T::ZERO {
        phase
    } else {
        T::TWO * T::PI - phase
    })
}
