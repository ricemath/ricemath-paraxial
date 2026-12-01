//! The cardinal points of a system from its ray transfer matrix: the power, the focal points,
//! the principal points and the nodal points.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn cardinal_points<T: Float>(m: RayMatrix<T>, index_in: T, index_out: T) -> Result<CardinalPoints<T>, Error>
//! ```
//!
//! Model: `m` is the non-reduced matrix of the crate (`crate::types`) of a system from a medium
//! of index `n1 = index_in` to a medium of index `n2 = index_out` (its determinant is `n1 / n2`;
//! the function does not check it and uses `r = n1 / n2`). The front points are coordinates
//! relative to the input plane, the back points relative to the output plane, along the
//! direction of light (`crate::types::CardinalPoints`). With `m = [[A, B], [C, D]]`:
//! power `P = -n2 C`; `F = D / C`; `F' = -A / C`; `H = (D - r) / C`; `H' = (1 - A) / C`;
//! `N = (D - 1) / C`; `N' = (r - A) / C`. In one medium the nodal points are the principal
//! points.
//!
//! Inputs, checked first in the order of the arguments: `m` each element finite
//! (`crate::error::check_matrix`, name `"m"`); `index_in`, `index_out` finite and greater than 0
//! (`check_positive`). `C = 0` (an afocal system) gives `Error::NoValue`; a result with a field
//! that is not finite gives `Error::NoValue` (`crate::error::fields`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! r = index_in / index_out
//! power = -(index_out * c); front_focal_point = d / c; back_focal_point = -(a / c)
//! front_principal_point = (d - r) / c; back_principal_point = (1 - a) / c
//! front_nodal_point = (d - 1) / c; back_nodal_point = (r - a) / c
//! ```

use crate::error::{Error, check_matrix, check_positive, fields, no_value};
use crate::float::Float;
use crate::types::{CardinalPoints, RayMatrix};

/// The power and six cardinal points of a non-reduced system matrix.
///
/// # Usage
/// Find focal, principal, and nodal points of a system; use
/// [`crate::thick_lens_focal_length`] for just one lens's effective focal length.
/// Matrix elements must be finite and indices finite and positive (dimensionless).
/// Use non-reduced slopes with determinant `index_in / index_out`; this is not checked.
/// `A, D` are dimensionless, `B` length, `C` inverse length. Points use that length
/// unit, front points from the input plane and back points from the output plane,
/// positive along light travel. Power is inverse length. Afocal systems have no finite points.
///
/// # Errors
/// [`Error::InvalidInput`] for a nonfinite `m` element or a nonfinite or nonpositive
/// `index_in` or `index_out`. [`Error::NoValue`] for `C = 0` or a nonfinite result field.
///
/// # Examples
/// ```
/// use ricemath_paraxial::{cardinal_points, thin_lens};
/// let c = cardinal_points(thin_lens(0.5_f64).unwrap(), 1.0, 1.0).unwrap(); // metres
/// assert_eq!(c.power.to_bits(), 2.0_f64.to_bits());
/// assert_eq!(c.front_focal_point.to_bits(), (-0.5_f64).to_bits());
/// assert_eq!(c.back_focal_point.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
/// [`crate::thick_lens_focal_length`] gives effective focal length;
/// [`crate::system_matrix`] combines elements; [`crate::trace_ray`] traces a ray.
pub fn cardinal_points<T: Float>(
    m: RayMatrix<T>,
    index_in: T,
    index_out: T,
) -> Result<CardinalPoints<T>, Error> {
    check_matrix("m", m)?;
    check_positive("index_in", index_in)?;
    check_positive("index_out", index_out)?;
    if m.c.abs() <= T::ZERO {
        return Err(no_value("an afocal system has no finite cardinal points"));
    }
    let r = index_in / index_out;
    let result = CardinalPoints {
        power: -(index_out * m.c),
        front_focal_point: m.d / m.c,
        back_focal_point: -(m.a / m.c),
        front_principal_point: (m.d - r) / m.c,
        back_principal_point: (T::ONE - m.a) / m.c,
        front_nodal_point: (m.d - T::ONE) / m.c,
        back_nodal_point: (r - m.a) / m.c,
    };
    fields(&[
        result.power,
        result.front_focal_point,
        result.back_focal_point,
        result.front_principal_point,
        result.back_principal_point,
        result.front_nodal_point,
        result.back_nodal_point,
    ])?;
    Ok(result)
}
