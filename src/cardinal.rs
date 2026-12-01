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
/// With `r = index_in / index_out` and `m = [[A, B], [C, D]]`, the power is
/// `P = -index_out C`, the focal points are `F = D/C`, `F' = -A/C`, the principal
/// points are `H = (D-r)/C`, `H' = (1-A)/C`, and the nodal points are
/// `N = (D-1)/C`, `N' = (r-A)/C`.
///
/// Points use the caller's length unit, front points relative to the input plane and
/// back points relative to the output plane, positive along propagation. Power uses
/// the inverse length unit. All matrix elements must be finite; indices must be
/// finite and positive. The determinant is assumed to be `r` and is not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"m"` for a nonfinite element, or `"index_in"` or
/// `"index_out"` for a nonfinite or nonpositive index, checked in argument order.
/// [`Error::NoValue`] means `C = 0` (an afocal system) or a nonfinite result field.
///
/// # Example
///
/// A thin lens with focal length 0.5 has these exact focal coordinates and power:
///
/// ```
/// let m = ricemath_paraxial::matrix::thin_lens(0.5_f64).unwrap();
/// let c = ricemath_paraxial::cardinal::cardinal_points(m, 1.0, 1.0).unwrap();
/// assert_eq!(c.power.to_bits(), 2.0_f64.to_bits());
/// assert_eq!(c.front_focal_point.to_bits(), (-0.5_f64).to_bits());
/// assert_eq!(c.back_focal_point.to_bits(), 0.5_f64.to_bits());
/// ```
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
