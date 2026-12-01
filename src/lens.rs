//! Lenses: the matrix and the focal length of a thick lens, and the image of a thin lens.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn thick_lens_matrix<T: Float>(curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> Result<RayMatrix<T>, Error>
//! pub fn thick_lens_focal_length<T: Float>(curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> Result<T, Error>
//! pub fn thin_lens_image<T: Float>(focal_length: T, object_distance: T) -> Result<Image<T>, Error>
//! ```
//!
//! Model: a lens of index `n` and centre thickness `t` in a medium of index `n0`, surface
//! curvatures `c1`, `c2` (`1 / R`, positive when the centre of curvature lies after the surface;
//! 0 for a flat surface). Surface powers `P1 = (n - n0) c1`, `P2 = (n0 - n) c2`; the lens power
//! `P = P1 + P2 - t P1 P2 / n`; the matrix from the first vertex to the second vertex
//! `[[1 - t P1 / n, t n0 / n], [-P / n0, 1 - t P2 / n]]` (the product of
//! `crate::matrix::curved_interface`, `crate::matrix::propagation`, `curved_interface`); the
//! effective focal length `n0 / P`. Thin lens (Gaussian form, real object before the lens):
//! `1/s + 1/s' = 1/f`, `s' = s f / (s - f)`, magnification `m = -s'/s = f / (f - s)`.
//!
//! Inputs, checked first in the order of the arguments: `curvature_1`, `curvature_2`,
//! `object_distance` finite (`check_finite`); `thickness` finite and at least 0 (else
//! `Error::InvalidInput` `"thickness"`: write the check with `check_finite` and
//! `crate::error::invalid`); `lens_index`, `medium_index` finite and greater than 0
//! (`check_positive`); `focal_length` finite and not 0 (`check_non_zero`). `P = 0` (an afocal
//! lens) gives `Error::NoValue`; `s = f` (the image at infinity) gives `Error::NoValue`; a
//! result that is not finite gives `Error::NoValue` (`crate::error::value`,
//! `crate::error::fields`, `crate::error::matrix_value`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! p1 = (n - n0) * c1;  p2 = (n0 - n) * c2;  p = (p1 + p2) - ((t * p1) * p2) / n
//! thick_lens_matrix:  a = 1 - (t * p1) / n; b = (t * n0) / n; c = -(p / n0); d = 1 - (t * p2) / n
//! thick_lens_focal_length:  n0 / p
//! thin_lens_image:  distance = if |s| >= |f| { f / (1 - f / s) } else { s / (s / f - 1) }
//!                   magnification = f / (f - s)
//! ```
//!
//! The textbook `s f / (s - f)` overflows in `f32` for the fixture row `f = 1e10`, `s = 1e30`.

use crate::error::{
    Error, check_finite, check_non_zero, check_positive, fields, matrix_value, value,
};
use crate::float::Float;
use crate::types::{Image, RayMatrix};

/// Checks thick lens inputs in argument order before any computation.
fn check_lens<T: Float>(c1: T, c2: T, thickness: T, n: T, n0: T) -> Result<(), Error> {
    check_finite("curvature_1", c1)?;
    check_finite("curvature_2", c2)?;
    check_finite("thickness", thickness)?;
    if thickness < T::ZERO {
        return Err(crate::error::invalid("thickness", "must be at least 0"));
    }
    check_positive("lens_index", n)?;
    check_positive("medium_index", n0)
}

/// The vertex matrix `[[1-t P1/n, t n0/n], [-P/n0, 1-t P2/n]]`, where
/// `P1=(n-n0)c1`, `P2=(n0-n)c2`, and `P=P1+P2-t P1 P2/n`.
///
/// Curvatures have inverse length units and are positive when the centre lies after the
/// surface. Thickness uses the same length unit; indices are dimensionless. Curvatures
/// must be finite, thickness finite and nonnegative, and both indices finite and positive.
/// The matrix uses height and slope in the medium, from the first vertex to the second.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means
/// a matrix element is not finite in the chosen type.
///
/// # Example
///
/// ```
/// let m = ricemath_paraxial::lens::thick_lens_matrix(0.0_f64, 0.0, 0.75, 1.5, 1.0).unwrap();
/// assert!((m.b - 0.5).abs() <= f64::EPSILON); // A plane slab of reduced thickness 0.5.
/// ```
pub fn thick_lens_matrix<T: Float>(
    curvature_1: T,
    curvature_2: T,
    thickness: T,
    lens_index: T,
    medium_index: T,
) -> Result<RayMatrix<T>, Error> {
    check_lens(
        curvature_1,
        curvature_2,
        thickness,
        lens_index,
        medium_index,
    )?;
    let p1 = (lens_index - medium_index) * curvature_1;
    let p2 = (medium_index - lens_index) * curvature_2;
    let p = (p1 + p2) - ((thickness * p1) * p2) / lens_index;
    matrix_value(RayMatrix::new(
        T::ONE - (thickness * p1) / lens_index,
        (thickness * medium_index) / lens_index,
        -(p / medium_index),
        T::ONE - (thickness * p2) / lens_index,
    ))
}

/// The effective focal length `n0/P`, where `P=P1+P2-t P1 P2/n`,
/// `P1=(n-n0)c1`, and `P2=(n0-n)c2`.
///
/// Curvatures have inverse length units, thickness and the result have length units,
/// and indices are dimensionless. Curvatures must be finite, thickness finite and
/// nonnegative, and both indices finite and positive. Curvature signs follow the module
/// convention; negative focal lengths describe diverging lenses.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means
/// the lens is afocal (`P=0`) or the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// let f = ricemath_paraxial::lens::thick_lens_focal_length(1.0_f64, -1.0, 0.0, 1.5, 1.0).unwrap();
/// assert!((f - 1.0).abs() <= f64::EPSILON);
/// ```
pub fn thick_lens_focal_length<T: Float>(
    curvature_1: T,
    curvature_2: T,
    thickness: T,
    lens_index: T,
    medium_index: T,
) -> Result<T, Error> {
    check_lens(
        curvature_1,
        curvature_2,
        thickness,
        lens_index,
        medium_index,
    )?;
    let p1 = (lens_index - medium_index) * curvature_1;
    let p2 = (medium_index - lens_index) * curvature_2;
    let p = (p1 + p2) - ((thickness * p1) * p2) / lens_index;
    value(medium_index / p)
}

/// The thin lens image `s'=s f/(s-f)` and magnification `m=f/(f-s)`.
/// The distance uses a ratio form to avoid overflowing the product `s f`.
///
/// Focal length and object and image distances use one length unit; magnification is
/// dimensionless. The focal length must be finite and nonzero; object distance must be
/// finite. A real object before the lens has `s>0`; a real image behind it has `s'>0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means
/// `s=f` (image at infinity) or either result field is not finite in the chosen type.
///
/// # Example
///
/// ```
/// let image = ricemath_paraxial::lens::thin_lens_image(0.5_f64, 1.0).unwrap();
/// assert!((image.distance - 1.0).abs() <= f64::EPSILON);
/// assert!((image.magnification + 1.0).abs() <= f64::EPSILON);
/// ```
pub fn thin_lens_image<T: Float>(focal_length: T, object_distance: T) -> Result<Image<T>, Error> {
    check_non_zero("focal_length", focal_length)?;
    check_finite("object_distance", object_distance)?;
    let distance = if object_distance.abs() >= focal_length.abs() {
        focal_length / (T::ONE - focal_length / object_distance)
    } else {
        object_distance / (object_distance / focal_length - T::ONE)
    };
    let image = Image {
        distance,
        magnification: focal_length / (focal_length - object_distance),
    };
    fields(&[image.distance, image.magnification])?;
    Ok(image)
}
