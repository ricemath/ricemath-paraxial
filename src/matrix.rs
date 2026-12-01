//! Ray transfer (ABCD) matrices: the elements (free propagation, a thin lens, a curved mirror,
//! a curved or flat refracting surface), the product of two matrices and of a sequence, the
//! trace of a ray, and the determinant.
//!
//! Row: seed. Spec: `spec/matrix.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), the functions of this module.
//!
//! Conventions (design point C2, `PLAN.md`): light travels in the direction of increasing `z`;
//! a ray is `(y, u)` with the slope `u` in the medium (not the reduced slope `n u`). Lengths are
//! in one unit of the caller; a curvature is `1 / R` in the inverse unit, so that a flat surface
//! is curvature 0.
//!
//! ```text
//! propagation(d)            [[1, d], [0, 1]]
//! thin_lens(f)              [[1, 0], [-1/f, 1]]
//! curved_mirror(c)          [[1, 0], [-2 c, 1]]      unfolded; c > 0 for a concave mirror
//! curved_interface(c, n1, n2)
//!                           [[1, 0], [(n1 - n2) c / n2, n1 / n2]]
//!                           c > 0 when the centre of curvature lies after the surface
//! compose(second, first)    second * first (the ray meets `first` first)
//! system_matrix(e)          e[k-1] * ... * e[1] * e[0]; the identity for no element
//! trace_ray(m, (y, u))      (a y + b u, c y + d u)
//! determinant(m)            a d - b c   (n1 / n2 for a system from index n1 to index n2)
//! ```
//!
//! Method: each product element is `x1 y1 + x2 y2` in this order, with no fused multiply-add
//! (`compose`: `a = s.a f.a + s.b f.c`, `b = s.a f.b + s.b f.d`, `c = s.c f.a + s.d f.c`,
//! `d = s.c f.b + s.d f.d`); `system_matrix` starts from the identity and multiplies each
//! element on the left. A result with an element that is not finite is
//! [`Error::NoValue`].

use crate::error::{
    Error, check_finite, check_matrix, check_non_zero, check_positive, check_ray, fields,
    matrix_value, value,
};
use crate::float::Float;
use crate::types::{Ray, RayMatrix};

/// `second * first` with no input check (the order of the module doc).
pub(crate) fn product<T: Float>(second: RayMatrix<T>, first: RayMatrix<T>) -> RayMatrix<T> {
    let (s, f) = (second, first);
    RayMatrix::new(
        s.a * f.a + s.b * f.c,
        s.a * f.b + s.b * f.d,
        s.c * f.a + s.d * f.c,
        s.c * f.b + s.d * f.d,
    )
}

/// The matrix of free propagation over the distance `distance` (in any medium):
/// `[[1, distance], [0, 1]]`. A negative distance propagates back.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"distance"` when the distance is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::propagation;
/// let m = propagation(0.25_f64).unwrap();
/// assert_eq!((m.a, m.b, m.c, m.d), (1.0, 0.25, 0.0, 1.0));
/// ```
pub fn propagation<T: Float>(distance: T) -> Result<RayMatrix<T>, Error> {
    check_finite("distance", distance)?;
    Ok(RayMatrix::new(T::ONE, distance, T::ZERO, T::ONE))
}

/// The matrix of a thin lens of focal length `focal_length` (negative for a diverging lens):
/// `[[1, 0], [-1/f, 1]]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"focal_length"` when it is not finite or is 0;
/// [`Error::NoValue`] when `1/f` is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::thin_lens;
/// let m = thin_lens(0.5_f64).unwrap();
/// assert_eq!(m.c, -2.0);
/// ```
pub fn thin_lens<T: Float>(focal_length: T) -> Result<RayMatrix<T>, Error> {
    check_non_zero("focal_length", focal_length)?;
    matrix_value(RayMatrix::new(
        T::ONE,
        T::ZERO,
        -(T::ONE / focal_length),
        T::ONE,
    ))
}

/// The matrix of a curved mirror of curvature `curvature` (`1 / R`), unfolded so that the
/// reflected ray continues in the direction of increasing `z`: `[[1, 0], [-2 c, 1]]`.
/// The curvature is positive for a concave (focusing) mirror; 0 is a flat mirror.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"curvature"` when it is not finite; [`Error::NoValue`] when
/// `2 c` is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::curved_mirror;
/// // A concave mirror of radius 2 has the focal length 1.
/// let m = curved_mirror(0.5_f64).unwrap();
/// assert_eq!(m.c, -1.0);
/// ```
pub fn curved_mirror<T: Float>(curvature: T) -> Result<RayMatrix<T>, Error> {
    check_finite("curvature", curvature)?;
    matrix_value(RayMatrix::new(
        T::ONE,
        T::ZERO,
        -(curvature * T::TWO),
        T::ONE,
    ))
}

/// The matrix of a spherical refracting surface of curvature `curvature` (`1 / R`; 0 for a
/// flat surface) from the index `index_before` to the index `index_after`:
/// `[[1, 0], [(n1 - n2) c / n2, n1 / n2]]`. The curvature is positive when the centre of
/// curvature lies after the surface.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"curvature"` (not finite), `"index_before"` or `"index_after"`
/// (not finite and greater than 0); [`Error::NoValue`] when an element is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::curved_interface;
/// // Air to glass at a surface of radius 50: the power is (1.5 - 1) / 50 = 0.01.
/// let m = curved_interface(0.02_f64, 1.0, 1.5).unwrap();
/// assert!((m.c * 1.5 + 0.01).abs() < 1e-16);
/// assert!((m.d - 1.0 / 1.5).abs() < 1e-16);
/// ```
pub fn curved_interface<T: Float>(
    curvature: T,
    index_before: T,
    index_after: T,
) -> Result<RayMatrix<T>, Error> {
    check_finite("curvature", curvature)?;
    check_positive("index_before", index_before)?;
    check_positive("index_after", index_after)?;
    matrix_value(RayMatrix::new(
        T::ONE,
        T::ZERO,
        ((index_before - index_after) * curvature) / index_after,
        index_before / index_after,
    ))
}

/// The matrix of two systems in sequence: `second * first`, where the ray meets `first`
/// first.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"second"` or `"first"` when an element is not finite;
/// [`Error::NoValue`] when an element of the product is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::{compose, propagation, thin_lens};
/// // A lens of focal length 2, then 2 units of free space: a parallel ray meets the axis.
/// let m = compose(propagation(2.0_f64).unwrap(), thin_lens(2.0).unwrap()).unwrap();
/// assert_eq!(m.a, 0.0);
/// ```
pub fn compose<T: Float>(second: RayMatrix<T>, first: RayMatrix<T>) -> Result<RayMatrix<T>, Error> {
    check_matrix("second", second)?;
    check_matrix("first", first)?;
    matrix_value(product(second, first))
}

/// The matrix of a sequence of elements, `elements[0]` met first:
/// `elements[k-1] * ... * elements[0]`; the identity for an empty slice.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"elements"` when an element of a matrix is not finite;
/// [`Error::NoValue`] when an element of the product is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::{propagation, system_matrix, thin_lens};
/// // 2f imaging: free space f, a lens f, free space f gives the Fourier matrix.
/// let f = 0.5_f64;
/// let m = system_matrix(&[propagation(f).unwrap(), thin_lens(f).unwrap(), propagation(f).unwrap()])
///     .unwrap();
/// assert_eq!((m.a, m.b, m.c, m.d), (0.0, 0.5, -2.0, 0.0));
/// ```
pub fn system_matrix<T: Float>(elements: &[RayMatrix<T>]) -> Result<RayMatrix<T>, Error> {
    for e in elements {
        check_matrix("elements", *e)?;
    }
    let mut m = RayMatrix::identity();
    for e in elements {
        m = product(*e, m);
    }
    matrix_value(m)
}

/// The ray at the output plane of the system `m` for the ray `ray` at its input plane:
/// `(a y + b u, c y + d u)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"m"` (an element not finite) or `"ray"` (the height or the slope
/// not finite); [`Error::NoValue`] when the height or the slope of the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::{thin_lens, trace_ray};
/// use ricemath_paraxial::Ray;
/// let r = trace_ray(thin_lens(0.25_f64).unwrap(), Ray::new(1.0, 0.0)).unwrap();
/// assert_eq!((r.height, r.slope), (1.0, -4.0));
/// ```
pub fn trace_ray<T: Float>(m: RayMatrix<T>, ray: Ray<T>) -> Result<Ray<T>, Error> {
    check_matrix("m", m)?;
    check_ray("ray", ray)?;
    let (y, u) = (ray.height, ray.slope);
    let out = Ray::new(m.a * y + m.b * u, m.c * y + m.d * u);
    fields(&[out.height, out.slope])?;
    Ok(out)
}

/// The determinant `a d - b c` of the matrix `m`. For the matrix of a system from a medium of
/// index `n1` to a medium of index `n2` it is `n1 / n2` (1 in one medium).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"m"` when an element is not finite; [`Error::NoValue`] when the
/// result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_paraxial::matrix::{curved_interface, determinant};
/// let d = determinant(curved_interface(0.02_f64, 1.0, 1.5).unwrap()).unwrap();
/// assert!((d - 1.0 / 1.5).abs() < 1e-16);
/// ```
pub fn determinant<T: Float>(m: RayMatrix<T>) -> Result<T, Error> {
    check_matrix("m", m)?;
    value(m.a * m.d - m.b * m.c)
}

#[cfg(test)]
mod tests {
    use super::{compose, curved_mirror, product, system_matrix, thin_lens};
    use crate::error::Error;
    use crate::types::RayMatrix;

    #[test]
    fn product_order() {
        let s = RayMatrix::new(1.0_f64, 2.0, 3.0, 4.0);
        let f = RayMatrix::new(5.0_f64, 6.0, 7.0, 8.0);
        assert_eq!(product(s, f), RayMatrix::new(19.0, 22.0, 43.0, 50.0));
        assert_eq!(compose(s, f), Ok(RayMatrix::new(19.0, 22.0, 43.0, 50.0)));
        assert_eq!(
            system_matrix(&[f, s]),
            Ok(RayMatrix::new(19.0, 22.0, 43.0, 50.0))
        );
        assert_eq!(system_matrix::<f32>(&[]), Ok(RayMatrix::identity()));
    }

    #[test]
    fn errors() {
        assert!(matches!(
            thin_lens(0.0_f64),
            Err(Error::InvalidInput {
                name: "focal_length",
                ..
            })
        ));
        assert!(matches!(thin_lens(1e-40_f32), Err(Error::NoValue { .. })));
        assert!(matches!(
            curved_mirror(f64::MAX),
            Err(Error::NoValue { .. })
        ));
        let bad = RayMatrix::new(1.0_f64, f64::NAN, 0.0, 1.0);
        assert!(matches!(
            system_matrix(&[RayMatrix::identity(), bad]),
            Err(Error::InvalidInput {
                name: "elements",
                ..
            })
        ));
    }
}
