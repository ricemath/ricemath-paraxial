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

pub use crate::cardinal_u::{g_parameter_propagate, g_parameter_u};
pub use crate::cavity_u::*;
use crate::error::{Error, check_finite, check_positive, fields, no_value, value};
use crate::float::Float;
pub use crate::q_group_u::{
    round_trip_gouy_propagate, round_trip_gouy_u, round_trip_q_propagate, round_trip_q_u,
    round_trip_stability_propagate, round_trip_stability_u,
};
use crate::types::{Complex, RayMatrix, Waist};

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

/// Computes one mirror's contribution to the stability of a two-mirror cavity.
/// Use it before evaluating the cavity's confined beam.
///
/// The cavity g parameter `1 - length * curvature` of one mirror.
///
/// # Usage
/// Compute one mirror's dimensionless g; use [`cavity_waist`] to check the whole cavity.
/// `length` is finite and positive; `curvature` is finite, in inverse length using
/// that same unit. It is `1/R`, positive for a concave mirror, zero for a flat one.
/// Do not pass the radius itself or infer two-mirror stability from one g alone.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `length`, or nonfinite
/// `curvature`. [`Error::NoValue`] when `1 - length * curvature` is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::g_parameter;
/// let g = g_parameter(1.0_f64, 0.5).unwrap(); // metres and inverse metres
/// assert_eq!(g.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
/// [`cavity_waist`] finds the mode; [`gouy_phase_one_pass`] gives its phase.
///
/// # References
/// Method: `docs/methods/cavity.md#g_parameter` (kind: definition).
///
/// # Further reading
///
/// [Optical cavities](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn g_parameter<T: Float>(length: T, curvature: T) -> Result<T, Error> {
    check_positive("length", length)?;
    check_finite("curvature", curvature)?;
    value(T::ONE - length * curvature)
}

/// Finds the narrowest beam radius and its location in a stable two-mirror cavity.
/// Use it to predict the cavity's beam focus.
///
/// The waist radius and its distance from mirror 1 of a stable two-mirror cavity.
///
/// # Usage
/// Find the mode waist; use [`mirror_spot_radii`] for the radii at the mirrors.
/// `length` and `wavelength` must be finite and positive in the same length unit;
/// curvatures finite in inverse length, positive for concave mirrors (zero is flat).
/// Use vacuum wavelength for index 1; in another medium pass vacuum wavelength / index.
/// Stability requires `0 < g1 g2 < 1`, with `g = 1 - length * curvature`;
/// only the symmetric confocal edge `g1 = g2 = 0` is accepted.
/// The returned position is measured from mirror 1 toward mirror 2, not from the centre.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `length` or `wavelength`,
/// or a nonfinite `curvature_1` or `curvature_2`. [`Error::NoValue`] for instability
/// (including edges other than symmetric confocal) or a nonfinite result field.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity_waist;
/// let w = cavity_waist(1.0_f64, 1.0, 1.0, 1e-6).unwrap(); // confocal, metres
/// let expected = (1e-6 / (2.0 * core::f64::consts::PI)).sqrt();
/// assert!((w.radius - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// assert_eq!(w.position.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
/// [`mirror_spot_radii`] gives mirror radii; [`gouy_phase_one_pass`] gives mode phase.
///
/// # References
/// Method: `docs/methods/cavity.md#cavity_waist` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Optical cavities](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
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

/// Finds the beam width on each mirror of a stable two-mirror cavity.
/// Use it to choose mirror sizes or estimate illuminated areas.
///
/// The spot radii `(w1, w2)` on the two mirrors of a stable two-mirror cavity.
///
/// # Usage
/// Find intensity radii `(w1, w2)` in mirror order; use [`cavity_waist`] for the waist.
/// `length` and `wavelength` must be finite and positive in the same length unit;
/// curvatures finite in inverse length, positive for concave mirrors (zero is flat).
/// Use vacuum wavelength for index 1; in another medium pass vacuum wavelength / index.
/// Stability requires `0 < g1 g2 < 1`, with `g = 1 - length * curvature`;
/// only the symmetric confocal edge `g1 = g2 = 0` is accepted.
/// The radii use the length unit; they are radii, not diameters.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `length` or `wavelength`,
/// or a nonfinite `curvature_1` or `curvature_2`. [`Error::NoValue`] for instability
/// (including edges other than symmetric confocal) or a nonfinite result field.
///
/// # Examples
/// ```
/// use ricemath_paraxial::mirror_spot_radii;
/// let (w1, w2) = mirror_spot_radii(1.0_f64, 1.0, 1.0, 1e-6).unwrap(); // metres
/// let expected = (1e-6 / core::f64::consts::PI).sqrt();
/// assert!((w1 - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// assert_eq!(w1.to_bits(), w2.to_bits());
/// ```
///
/// # See also
/// [`cavity_waist`] gives waist radius and position; [`g_parameter`] characterizes one mirror.
///
/// # References
/// Method: `docs/methods/cavity.md#mirror_spot_radii` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Optical cavities](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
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

/// Finds the extra focusing phase accumulated between two cavity mirrors.
/// Use it for the phase of one pass through a stable cavity.
///
/// The Gouy phase of one pass, in radians, in `[0, pi]`.
///
/// # Usage
/// Find the mode's phase over one mirror-to-mirror pass; use [`crate::gouy_phase`]
/// for the phase at a coordinate of a beam with known Rayleigh range.
/// `length` must be finite and positive; curvatures finite, in its inverse length unit,
/// positive for concave mirrors and zero for flat ones. Stability requires
/// `0 < g1 g2 < 1`, or the symmetric confocal limit `g1 = g2 = 0`.
/// The result is radians, not degrees or the phase for a round trip.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or nonpositive `length`, or nonfinite
/// `curvature_1` or `curvature_2`. [`Error::NoValue`] for instability (including
/// edges other than symmetric confocal) or a nonfinite phase.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gouy_phase_one_pass;
/// let phase = gouy_phase_one_pass(1.0_f64, 1.0, 1.0).unwrap(); // confocal
/// assert_eq!(phase.to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
/// ```
///
/// # See also
/// [`crate::gouy_phase`] gives beam phase at z; [`cavity_waist`] finds the cavity waist.
///
/// # References
/// Method: `docs/methods/cavity.md#gouy_phase_one_pass` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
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
    value(Float::atan2(t.q.sqrt(), signed))
}

/// Checks whether a full circuit of an optical cavity confines rays.
/// Use it to test a round-trip matrix before finding its repeating beam.
///
/// The half trace `(A + D) / 2` of a stable round-trip matrix.
///
/// # Usage
/// Caller supplies determinant one in the same medium; stability requires `|half trace| < 1`.
/// # Errors
/// Nonfinite elements give [`Error::InvalidInput`]; instability or `B = 0` gives [`Error::NoValue`].
/// # Examples
/// ```
/// assert!(ricemath_paraxial::cavity::round_trip_stability(
///     ricemath_paraxial::RayMatrix::new(0.0_f64, 1.0, -1.0, 0.0)).unwrap().abs() < 1e-15);
/// ```
///
/// # See also
/// [`round_trip_q`] computes the stable mode; [`round_trip_gouy`] gives its phase.
///
/// # References
/// Method: `docs/methods/cavity.md#round_trip_stability` (kind: definition).
///
/// # Further reading
///
/// [Optical cavity stability](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_stability<T: Float>(m: RayMatrix<T>) -> Result<T, Error> {
    crate::error::check_matrix("m", m)?;
    let trace = m.a * T::HALF + m.d * T::HALF;
    if trace.abs() >= T::ONE || m.b.abs() <= T::ZERO {
        return Err(no_value("the round-trip matrix has no stable mode"));
    }
    Ok(trace)
}

/// Finds the Gaussian beam parameter that repeats after a full cavity circuit.
/// Use it to recover the beam supported by a stable round-trip matrix.
///
/// The self-consistent beam parameter `q` with `Im(1/q) < 0`.
///
/// # Usage
/// For a determinant-one matrix, `1/q = (D-A)/(2B) - i sqrt(1-t²)/|B|`, where `t = (A+D)/2`. The root uses `(1-t)(1+t)`. A scaled reciprocal using `hypot` avoids squaring large or small quantities. The reference plane is the start of the caller's round trip; `q` uses the caller's length unit.
/// # Errors
/// Nonfinite inputs give [`Error::InvalidInput`]. Instability, `B = 0`, or a mode
/// without finite components and positive imaginary part gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_paraxial::{cavity::round_trip_q, RayMatrix};
/// let q = round_trip_q(RayMatrix::new(0.0_f64, 2.0, -0.5, 0.0)).unwrap();
/// assert!((q.im - 2.0).abs() < 1e-14);
/// ```
///
/// # See also
/// [`round_trip_stability`] checks stability; [`crate::transform_q`] propagates the mode.
///
/// # References
/// Method: `docs/methods/cavity.md#round_trip_q` (kind: derived).
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) on English Wikipedia.
pub fn round_trip_q<T: Float>(m: RayMatrix<T>) -> Result<Complex<T>, Error> {
    let t = round_trip_stability(m)?;
    let s = ((T::ONE - t) * (T::ONE + t)).sqrt();
    let h = m.d * T::HALF - m.a * T::HALF;
    let norm = Float::hypot(h, s);
    let re = (m.b / norm) * (h / norm);
    let im = (m.b.abs() / norm) * (s / norm);
    fields(&[re, im])?;
    if im <= T::ZERO {
        return Err(no_value(
            "the mode has no representable positive imaginary part",
        ));
    }
    Ok(Complex::new(re, im))
}

/// Finds the extra focusing phase accumulated around a full cavity circuit.
/// Use it to track phase from a stable round-trip matrix.
///
/// The round-trip Gouy phase in radians, in `[0, 2 pi)`.
///
/// # Usage
/// For a determinant-one matrix, `theta = atan2(sqrt((1-t)(1+t)), t)`, `t = (A+D)/2`. Return `theta` for positive `B`, `2 pi - theta` for negative `B`. This branch equals twice the two-mirror one-pass phase.
/// # Errors
/// Nonfinite elements give [`Error::InvalidInput`]; instability or `B = 0` gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_paraxial::{cavity::round_trip_gouy, RayMatrix};
/// let phase = round_trip_gouy(RayMatrix::new(0.0_f64, 1.0, -1.0, 0.0)).unwrap();
/// assert!((phase - core::f64::consts::FRAC_PI_2).abs() < 1e-14);
/// ```
///
/// # See also
/// [`round_trip_q`] gives the mode; [`gouy_phase_one_pass`] gives the two-mirror one-pass phase.
///
/// # References
/// Method: `docs/methods/cavity.md#round_trip_gouy` (kind: published).
/// Source not complete yet: published formula; no source was read, locator missing.
/// - Kogelnik, H.; Li, T. (1966). Laser Beams and Resonators. Applied Optics 5(10), 1550.
///   doi:10.1364/ao.5.001550 Locator: missing; not read.
/// - Siegman, A. E. (1986). Lasers. University Science Books. Locator: missing; not read.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn round_trip_gouy<T: Float>(m: RayMatrix<T>) -> Result<T, Error> {
    let t = round_trip_stability(m)?;
    let phase = Float::atan2(((T::ONE - t) * (T::ONE + t)).sqrt(), t);
    Ok(if m.b > T::ZERO {
        phase
    } else {
        T::TWO * T::PI - phase
    })
}
