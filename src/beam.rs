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

use crate::error::{Error, check_matrix, check_positive, fields, invalid, no_value};
use crate::float::Float;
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

/// The beam parameter after a ray transfer matrix: `q' = (A q + B) / (C q + D)`.
///
/// `q = z + i zR` is a length. `z` is the coordinate of this plane relative to the waist and
/// `zR` is the Rayleigh range in the medium at this plane. The matrix is the non-reduced
/// matrix of the crate, so the same law holds when the index changes. Lengths are in one unit
/// of the caller. The quotient is Smith's division, in the operation order of the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"m"` when an element is not finite, or `"q"` when a part is not
/// finite or `q.im` is not greater than 0. [`Error::NoValue`] when `C q + D` is zero or a
/// part of `q'` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::{Complex, RayMatrix};
/// // The identity system leaves q unchanged (both parts exact).
/// let q = Complex::new(0.25_f64, 1.0);
/// let out = ricemath_paraxial::beam::transform_q(RayMatrix::identity(), q).unwrap();
/// assert_eq!((out.re, out.im), (0.25, 1.0));
/// ```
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

/// The waist after a system, from the input waist and the q law.
///
/// `waist.position` is the input waist relative to the input plane, negative when the waist
/// lies before that plane (a length, in the caller's unit). `wavelength` is the vacuum
/// wavelength in that unit. `index_in` and `index_out` are refractive indices (no unit).
/// The input parameter is `q1 = -position + i zR1` with
/// `zR1 = pi * index_in * w0^2 / wavelength`, and the output waist, relative to the output
/// plane, is `radius = sqrt(wavelength * Im(q2) / (pi * index_out))`, `position = -Re(q2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"m"` when an element is not finite; `"waist"` when the radius is
/// not finite and greater than 0 or the position is not finite; `"wavelength"`, `"index_in"`
/// or `"index_out"` when the value is not finite and greater than 0. [`Error::NoValue`] when
/// `C q + D` is zero, `Im(q2)` is not greater than 0, or a field of the waist is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::Waist;
/// use ricemath_paraxial::matrix::thin_lens;
/// // A waist with zR = f = 1 sits on a thin lens. The new waist is at f/2 and its radius
/// // is w0 / sqrt(2), within 1e-12.
/// let focal = 1.0_f64;
/// let w0 = 1.0_f64;
/// let out = ricemath_paraxial::beam::waist_after_system(
///     thin_lens(focal).unwrap(),
///     Waist::new(w0, 0.0),
///     core::f64::consts::PI,
///     1.0,
///     1.0,
/// )
/// .unwrap();
/// assert!((out.position - 0.5).abs() <= 1e-12);
/// assert!((out.radius - 1.0 / 2.0_f64.sqrt()).abs() <= 1e-12);
/// ```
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
