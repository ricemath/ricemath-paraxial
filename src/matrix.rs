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
    matrix_value, no_value, value,
};
use crate::float::Float;
use crate::types::{Ray, RayMatrix};

pub use crate::matrix_group_u::{
    compose_propagate, compose_u, determinant_propagate, determinant_u, matrix_power_propagate,
    matrix_power_u, trace_ray_propagate, trace_ray_u,
};
pub use crate::matrix_u::{
    curved_interface_propagate, curved_interface_u, curved_mirror_propagate, curved_mirror_u,
    grin_medium_propagate, grin_medium_u, propagation_propagate, propagation_u,
    real_refract_propagate, real_refract_u, real_transfer_propagate, real_transfer_u,
    thin_lens_propagate, thin_lens_u,
};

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

/// Builds the rule for a ray crossing a gap.
/// Use it for travel between optical parts.
///
/// The matrix of free propagation over the distance `distance` (in any medium):
/// `[[1, distance], [0, 1]]`. A negative distance propagates back.
///
/// # Usage
///
/// Use it for the free space between elements, in any medium; for a refracting surface use
/// [`curved_interface`]. `distance` is a length in the one unit of the caller, any finite value
/// in `f32` or `f64`; a negative value propagates back.
/// Common mistake: a distance in a unit other than that of the focal lengths and radii.
/// Do not divide the distance by the index: the slope of a ray is not the reduced slope `n u`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"distance"` when the distance is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::propagation;
/// // A quarter of a length unit of free space.
/// let m = propagation(0.25_f64)?;
/// assert_eq!((m.a, m.b, m.c, m.d), (1.0, 0.25, 0.0, 1.0));
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`thin_lens`]: changes the slope, not the height.
/// - [`system_matrix`]: puts the distances and the other elements in sequence.
/// - [`trace_ray`]: applies the matrix to a ray.
///
/// # References
/// Method: `docs/methods/matrix.md#propagation` (kind: definition).
///
/// # Further reading
///
/// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn propagation<T: Float>(distance: T) -> Result<RayMatrix<T>, Error> {
    check_finite("distance", distance)?;
    Ok(RayMatrix::new(T::ONE, distance, T::ZERO, T::ONE))
}

/// Builds the rule for a ray crossing a lens with negligible thickness.
/// Use it when both sides of the lens share one medium.
///
/// The matrix of a thin lens of focal length `focal_length` (negative for a diverging lens):
/// `[[1, 0], [-1/f, 1]]`.
///
/// # Usage
///
/// Use it for a lens of negligible thickness with the same medium on both sides; for a thick lens
/// use [`thick_lens_matrix`](crate::thick_lens_matrix). `focal_length` is a length in the unit of
/// the caller, finite and not 0; negative for a diverging lens.
/// In `f32` a very small focal length (for example `1e-40`) has no finite `1/f`.
/// Common mistakes: passing the power `1/f` or a radius of curvature as the focal length; 0 for
/// "no lens" (use [`RayMatrix::identity`]).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"focal_length"` when it is NaN, infinite or 0.
/// - [`Error::NoValue`] when `1/f` is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::thin_lens;
/// // A converging lens of focal length 0.5.
/// let m = thin_lens(0.5_f64)?;
/// assert_eq!((m.a, m.b, m.c, m.d), (1.0, 0.0, -2.0, 1.0));
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`curved_mirror`]: the same form of matrix, from the curvature of a mirror.
/// - [`thick_lens_matrix`](crate::thick_lens_matrix): a lens with a thickness and two surfaces.
/// - [`thin_lens_image`](crate::thin_lens_image): the image distance and magnification.
///
/// # References
/// Method: `docs/methods/matrix.md#thin_lens` (kind: definition).
///
/// # Further reading
///
/// [Thin lenses](https://en.wikipedia.org/wiki/Thin_lens) on English Wikipedia.
pub fn thin_lens<T: Float>(focal_length: T) -> Result<RayMatrix<T>, Error> {
    check_non_zero("focal_length", focal_length)?;
    matrix_value(RayMatrix::new(
        T::ONE,
        T::ZERO,
        -(T::ONE / focal_length),
        T::ONE,
    ))
}

/// Builds the rule for reflection from a curved mirror.
/// Use it to follow reflected light along an unfolded optical path.
///
/// The matrix of a curved mirror of curvature `curvature` (`1 / R`), unfolded so that the
/// reflected ray continues in the direction of increasing `z`: `[[1, 0], [-2 c, 1]]`.
/// The curvature is positive for a concave (focusing) mirror; 0 is a flat mirror.
///
/// # Usage
///
/// Use it for a mirror, unfolded; for a refracting surface use [`curved_interface`].
/// `curvature` is `1 / R` in the inverse of the length unit of the caller, any finite value:
/// positive for a concave mirror, negative for a convex one, 0 for a flat one.
/// Common mistakes: passing the radius `R` or the focal length `R / 2` as the curvature; a flat
/// mirror is curvature 0, not an infinite radius.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"curvature"` when it is NaN or infinite.
/// - [`Error::NoValue`] when `2 c` is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::curved_mirror;
/// // A concave mirror of radius 2 has the focal length 1.
/// let m = curved_mirror(0.5_f64)?;
/// assert_eq!((m.a, m.b, m.c, m.d), (1.0, 0.0, -1.0, 1.0));
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`thin_lens`]: the same form of matrix, from a focal length.
/// - [`curved_interface`]: refraction at a curved surface, not reflection.
/// - [`g_parameter`](crate::g_parameter): the stability parameter of a mirror in a cavity.
///
/// # References
/// Method: `docs/methods/matrix.md#curved_mirror` (kind: derived).
///
/// # Further reading
///
/// [Curved mirrors](https://en.wikipedia.org/wiki/Curved_mirror) on English Wikipedia.
pub fn curved_mirror<T: Float>(curvature: T) -> Result<RayMatrix<T>, Error> {
    check_finite("curvature", curvature)?;
    matrix_value(RayMatrix::new(
        T::ONE,
        T::ZERO,
        -(curvature * T::TWO),
        T::ONE,
    ))
}

/// Builds the rule for bending light at one curved or flat surface.
/// Use it when a ray crosses between two media.
///
/// The matrix of a spherical refracting surface of curvature `curvature` (`1 / R`; 0 for a
/// flat surface) from the index `index_before` to the index `index_after`:
/// `[[1, 0], [(n1 - n2) c / n2, n1 / n2]]`. The curvature is positive when the centre of
/// curvature lies after the surface.
///
/// # Usage
///
/// Use it for one refracting surface; for a whole lens use
/// [`thick_lens_matrix`](crate::thick_lens_matrix), for a mirror [`curved_mirror`].
/// `curvature` is `1 / R` (inverse length, finite; 0 is flat; positive when the centre lies after
/// the surface). The indices are dimensionless, finite and greater than 0.
/// Common mistakes: swapping `index_before` and `index_after`; passing the radius for the
/// curvature; using the result with reduced slopes `n u` (the slopes here are `u`).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"curvature"` when it is NaN or infinite.
/// - [`Error::InvalidInput`] `"index_before"` or `"index_after"` when it is not finite and
///   greater than 0.
/// - [`Error::NoValue`] when an element of the matrix is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::curved_interface;
/// // Air to glass at a surface of radius 50: the power is (1.5 - 1) / 50 = 0.01.
/// let m = curved_interface(0.02_f64, 1.0, 1.5)?;
/// assert!((m.c * 1.5 + 0.01).abs() < 1e-16);
/// assert!((m.d - 1.0 / 1.5).abs() < 1e-16);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`thick_lens_matrix`](crate::thick_lens_matrix): two surfaces and the glass between them.
/// - [`curved_mirror`]: reflection at a curved surface.
/// - [`surface_seidel`](crate::surface_seidel): the third-order aberrations of this surface.
///
/// # References
/// Method: `docs/methods/matrix.md#curved_interface` (kind: derived).
///
/// # Further reading
///
/// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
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

/// Combines two optical systems into one ray matrix.
/// Use it when light meets the first system and then the second.
///
/// The matrix of two systems in sequence: `second * first`, where the ray meets `first`
/// first.
///
/// # Usage
///
/// Use it to join two systems; for three or more elements use [`system_matrix`].
/// The ray meets `first` first, so the argument order is `(second, first)`.
/// Each element of both matrices must be finite (`b` is a length, `c` an inverse length, `a` and
/// `d` are ratios); use one length unit and one float type for both.
/// Common mistake: passing the matrices in the order that the light meets them.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"second"` or `"first"` when an element of that matrix is not finite.
/// - [`Error::NoValue`] when an element of the product is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{compose, propagation, thin_lens};
/// // A lens of focal length 2, then 2 units of free space: a parallel ray meets the axis.
/// let m = compose(propagation(2.0_f64)?, thin_lens(2.0)?)?;
/// assert_eq!(m.a, 0.0);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`system_matrix`]: a slice of elements, in the order that the light meets them.
/// - [`trace_ray`]: applies a matrix to a ray, not to a matrix.
/// - [`determinant`]: a check of the product.
///
/// # References
/// Method: `docs/methods/matrix.md#compose` (kind: definition).
///
/// # Further reading
///
/// [Matrix multiplication](https://en.wikipedia.org/wiki/Matrix_multiplication) on English Wikipedia.
pub fn compose<T: Float>(second: RayMatrix<T>, first: RayMatrix<T>) -> Result<RayMatrix<T>, Error> {
    check_matrix("second", second)?;
    check_matrix("first", first)?;
    matrix_value(product(second, first))
}
/// Builds the ray matrix for a medium whose refractive index varies quadratically away from the axis.
/// Use it for travel inside a graded-index optical element.
///
/// Quadratic graded-index medium, with slopes measured inside the medium.
/// # Usage
/// Signed `length`, nonnegative inverse-length `gradient`: `[[cos(gL), L sinc(gL)], [-g sin(gL), cos(gL)]]`.
/// # Errors
/// Invalid finite-domain inputs name `length` or `gradient`; nonfinite results give [`Error::NoValue`].
/// # Units
/// `length` is in the length unit of the caller; `gradient` is in 1 / (that unit). The matrix has `a`, `d`
/// without unit, `b` in the length unit and `c` in 1 / (length unit).
/// # Precision
/// `sin` and `cos` are evaluated in `f64` through `libm` and rounded to the caller type; the other
/// operations run in the caller type (`f32` or `f64`).
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::grin_medium;
/// assert_eq!(grin_medium(2.0_f64, 0.0)?.b, 2.0);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
/// # See also
/// [`propagation`], [`matrix_power`].
///
/// # References
/// Method: `docs/methods/matrix.md#grin_medium` (kind: derived).
///
/// # Further reading
///
/// [Gradient-index optics](https://en.wikipedia.org/wiki/Gradient-index_optics) on English Wikipedia.
pub fn grin_medium<T: Float>(length: T, gradient: T) -> Result<RayMatrix<T>, Error> {
    check_finite("length", length)?;
    check_finite("gradient", gradient)?;
    if gradient < T::ZERO {
        return Err(crate::error::invalid("gradient", "must be nonnegative"));
    }
    if gradient.abs() <= T::ZERO {
        return propagation(length);
    }
    let x = value(gradient * length)?;
    let s = T::from_f64(libm::sin(x.to_f64()));
    let c = T::from_f64(libm::cos(x.to_f64()));
    let sinc = if x.abs() < T::from_f64(1e-4) {
        T::ONE - x * x / T::from_f64(6.0)
    } else {
        s / x
    };
    matrix_value(RayMatrix::new(c, length * sinc, -gradient * s, c))
}
/// Combines repeated passes through the same ray matrix.
/// Use it for a repeating optical cell or path.
///
/// The n-th power of a ray matrix, using binary exponentiation.
/// # Usage
/// Repeated passes: finite entries required even for `n = 0` (identity); `n = 1` returns `m` exactly.
/// # Errors
/// [`Error::InvalidInput`] names `m` for nonfinite input; [`Error::NoValue`] for nonfinite products.
/// # Units
/// Input and output are ray matrices in the units of the caller: `a`, `d` without unit, `b` in a
/// length unit, `c` in 1 / (length unit). `n` is a count without unit. The result has the same units.
/// # Precision
/// All products run in the caller type (`f32` or `f64`); there is no `f64` evaluation for `f32`.
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::{matrix_power, propagation};
/// assert_eq!(matrix_power(propagation(0.5_f64)?, 4)?.b, 2.0);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
/// # See also
/// [`compose`], [`system_matrix`].
///
/// # References
/// Method: `docs/methods/matrix.md#matrix_power` (kind: derived).
///
/// # Further reading
///
/// [Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring) on English Wikipedia.
pub fn matrix_power<T: Float>(m: RayMatrix<T>, n: u32) -> Result<RayMatrix<T>, Error> {
    check_matrix("m", m)?;
    if n == 1 {
        return Ok(m);
    }
    let (mut result, mut power, mut remaining) = (RayMatrix::identity(), m, n);
    while remaining > 0 {
        if remaining & 1 != 0 {
            result = matrix_value(product(power, result))?;
        }
        remaining >>= 1;
        if remaining > 0 {
            power = matrix_value(product(power, power))?;
        }
    }
    Ok(result)
}

/// Combines an ordered list of optical parts into one ray matrix.
/// Use it to describe a whole optical path.
///
/// The matrix of a sequence of elements, `elements[0]` met first:
/// `elements[k-1] * ... * elements[0]`; the identity for an empty slice.
///
/// # Usage
///
/// Use it for a sequence of elements, `elements[0]` met first; for two matrices [`compose`] does
/// the same with the arguments in the order `(second, first)`.
/// Each element of each matrix must be finite; use one length unit and one float type.
/// An empty slice gives the identity, not an error.
/// Common mistakes: listing the elements in the order of the written matrix product (last
/// first); leaving out the free space between two elements.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"elements"` when an element of a matrix is not finite.
/// - [`Error::NoValue`] when an element of the product is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{propagation, system_matrix, thin_lens};
/// // Free space f, a lens f, free space f gives the Fourier transform matrix.
/// let f = 0.5_f64;
/// let m = system_matrix(&[propagation(f)?, thin_lens(f)?, propagation(f)?])?;
/// assert_eq!((m.a, m.b, m.c, m.d), (0.0, 0.5, -2.0, 0.0));
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`compose`]: the product of exactly two matrices.
/// - [`trace_ray`]: the output ray of the system.
/// - [`cardinal_points`](crate::cardinal_points): focal, principal and nodal points of the system.
/// - [`waist_after_system`](crate::waist_after_system): a Gaussian beam through the system.
///
/// # References
/// Method: `docs/methods/matrix.md#system_matrix` (kind: definition).
///
/// # Further reading
///
/// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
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

/// Finds a ray's height and slope after an optical system.
/// Use it to follow a ray through a known system matrix.
///
/// The ray at the output plane of the system `m` for the ray `ray` at its input plane:
/// `(a y + b u, c y + d u)`.
///
/// # Usage
///
/// Use it to send one paraxial ray through a matrix; for a Gaussian beam use
/// [`transform_q`](crate::transform_q).
/// `ray` is the height (a length in the unit of the matrix) and the slope `u = dy/dz` (radians in
/// the paraxial sense) at the input plane; both finite, as is each element of `m`.
/// Common mistakes: a slope in degrees or the reduced slope `n u`; swapping height and slope in
/// `Ray::new(height, slope)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"` when an element of the matrix is not finite.
/// - [`Error::InvalidInput`] `"ray"` when the height or the slope is not finite.
/// - [`Error::NoValue`] when the height or the slope of the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{Ray, thin_lens, trace_ray};
/// // A ray parallel to the axis at height 1 through a lens of focal length 0.25.
/// let r = trace_ray(thin_lens(0.25_f64)?, Ray::new(1.0, 0.0))?;
/// assert_eq!((r.height, r.slope), (1.0, -4.0));
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`system_matrix`]: builds the matrix of a whole system first.
/// - [`transform_q`](crate::transform_q): the beam parameter `q` through the same matrix.
/// - [`surface_seidel`](crate::surface_seidel): takes the marginal and chief rays at a surface.
///
/// # References
/// Method: `docs/methods/matrix.md#trace_ray` (kind: definition).
///
/// # Further reading
///
/// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn trace_ray<T: Float>(m: RayMatrix<T>, ray: Ray<T>) -> Result<Ray<T>, Error> {
    check_matrix("m", m)?;
    check_ray("ray", ray)?;
    let (y, u) = (ray.height, ray.slope);
    let out = Ray::new(m.a * y + m.b * u, m.c * y + m.d * u);
    fields(&[out.height, out.slope])?;
    Ok(out)
}

/// Finds a ray after it bends at a spherical or flat surface.
/// Use it when the small-angle approximation is insufficient.
///
/// Exact (real) meridional refraction of a ray at a spherical surface of curvature
/// `curvature`, from the medium of index `index_before` into that of `index_after`.
/// The ray is `(y, tan U)` at the vertex tangent plane; the result is the refracted ray
/// carried back to the same plane.
///
/// # Usage
///
/// Use it when the paraxial [`curved_interface`] is not exact enough (large heights or slopes).
/// `curvature` is `1 / R` (0 for a plane, positive when the centre lies after the surface),
/// both indices are positive, the ray height is in the unit of the radius, the slope is
/// `tan U` with `|U| < pi / 2`.
/// Method (direction cosines, no trigonometric function): with `L = t / sqrt(1 + t^2)`,
/// `M = 1 / sqrt(1 + t^2)` and `B = M - c y L`, the path to the near root is
/// `s = c y^2 / (B + sqrt(B^2 - c^2 y^2))`; the point is `(y + s L, s M)`; the unit normal is
/// `N = (-c Y, 1 - c Z)`; `cos I = L N_y + M N_z`, `sin I = L N_z - M N_y`;
/// with `mu = n / n'`, `cos I' = sqrt(1 - mu^2 sin^2 I)` and
/// `g = (n'^2 - n^2) / n'^2 / (cos I' + mu cos I)` the new direction is `mu d + g N`; the
/// slope is `d_y / d_z` and the height at the vertex plane is `Y - Z d_y / d_z`.
/// Common mistake: to pass the paraxial slope `n u` instead of `tan U`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"curvature"`, `"index_before"`, `"index_after"` or `"ray"`
///   when a value is not finite or an index is not positive.
/// - [`Error::NoValue`] when the ray misses the sphere, at total internal reflection, when the
///   ray does not meet the near branch going forward, or when `|U'| >= pi / 2`.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::Ray;
/// use ricemath_paraxial::matrix::real_refract;
/// // A flat surface obeys Snell's law: sin U' = sin U / 1.5.
/// let r = real_refract(0.0_f64, 1.0, 1.5, Ray::new(0.0, 1.0))?;
/// let sin_out = r.slope / (1.0 + r.slope * r.slope).sqrt();
/// assert!((sin_out - (0.5_f64).sqrt() / 1.5).abs() < 1e-15);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`curved_interface`]: the paraxial limit of this function.
/// - [`real_transfer`]: the straight path between two surfaces.
///
/// # References
/// Method: `docs/methods/matrix.md#real_refract` (kind: derived).
///
/// # Further reading
///
/// [Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law) on English Wikipedia.
pub fn real_refract<T: Float>(
    curvature: T,
    index_before: T,
    index_after: T,
    ray: Ray<T>,
) -> Result<Ray<T>, Error> {
    check_finite("curvature", curvature)?;
    check_positive("index_before", index_before)?;
    check_positive("index_after", index_after)?;
    check_ray("ray", ray)?;
    let (c, y, t) = (curvature, ray.height, ray.slope);
    let m = T::ONE / (T::ONE + t * t).sqrt();
    let l = t * m;
    let b = m - c * y * l;
    let disc = b * b - c * y * (c * y);
    if disc < T::ZERO || b <= T::ZERO {
        return Err(no_value(
            "the ray does not meet the near branch of the sphere",
        ));
    }
    let s = c * y * y / (b + disc.sqrt());
    let (py, pz) = (y + s * l, s * m);
    let (ny, nz) = (T::ZERO - c * py, T::ONE - c * pz);
    let cos_i = l * ny + m * nz;
    let sin_i = l * nz - m * ny;
    let mu = index_before / index_after;
    let k = T::ONE - mu * mu * (sin_i * sin_i);
    if cos_i <= T::ZERO || k < T::ZERO {
        return Err(no_value(
            "total internal reflection or no forward incidence",
        ));
    }
    let cos_r = k.sqrt();
    let g = ((index_after - index_before) * (index_after + index_before)
        / (index_after * index_after))
        / (cos_r + mu * cos_i);
    let (dy, dz) = (mu * l + g * ny, mu * m + g * nz);
    if dz <= T::ZERO {
        return Err(no_value("the refracted ray is not travelling forward"));
    }
    let slope = dy / dz;
    let out = Ray::new(py - pz * slope, slope);
    fields(&[out.height, out.slope])?;
    Ok(out)
}

/// Finds a ray after straight travel along the optical axis.
/// Use it between exact surface refraction calculations.
///
/// Exact transfer of a meridional ray over `distance` along the axis: `y + distance tan U`.
///
/// # Usage
///
/// Use it between two [`real_refract`] calls; the ray is `(y, tan U)`, the slope does not
/// change. A negative distance carries the ray back.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"distance"` or `"ray"` when a value is not finite.
/// - [`Error::NoValue`] when the new height is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::Ray;
/// use ricemath_paraxial::matrix::real_transfer;
/// let r = real_transfer(2.0_f64, Ray::new(1.0, 0.5))?;
/// assert_eq!((r.height, r.slope), (2.0, 0.5));
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`propagation`]: the paraxial matrix of the same transfer.
/// - [`real_refract`]: the exact refraction.
///
/// # References
/// Method: `docs/methods/matrix.md#real_transfer` (kind: definition).
///
/// # Further reading
///
/// [Ray optics](https://en.wikipedia.org/wiki/Geometrical_optics) on English Wikipedia.
pub fn real_transfer<T: Float>(distance: T, ray: Ray<T>) -> Result<Ray<T>, Error> {
    check_finite("distance", distance)?;
    check_ray("ray", ray)?;
    let out = Ray::new(ray.height + distance * ray.slope, ray.slope);
    fields(&[out.height, out.slope])?;
    Ok(out)
}

/// Computes a number that describes how a ray matrix scales areas in height-slope coordinates.
/// Use it to check the matrix against the input and output refractive indices.
///
/// The determinant `a d - b c` of the matrix `m`. For the matrix of a system from a medium of
/// index `n1` to a medium of index `n2` it is `n1 / n2` (1 in one medium).
///
/// # Usage
///
/// Use it to check a matrix: the result is `n1 / n2` from index `n1` to index `n2`, 1 in one
/// medium. To get the output of the system use [`trace_ray`].
/// Each element of `m` must be finite; the result is a ratio with no unit.
/// `a d - b c` subtracts two products, so compare it with a tolerance, not with exact equality;
/// `f64` keeps more digits than `f32`.
/// Common mistake: to expect 1 for a system that starts and ends in different media.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"` when an element is not finite.
/// - [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{curved_interface, determinant};
/// // Air to glass: the determinant is n1 / n2.
/// let d = determinant(curved_interface(0.02_f64, 1.0, 1.5)?)?;
/// assert!((d - 1.0 / 1.5).abs() < 1e-16);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`curved_interface`]: an element with a determinant other than 1.
/// - [`compose`]: the determinant of a product is the product of the determinants.
/// - [`system_matrix`]: the matrix of a whole system to check.
///
/// # References
/// Method: `docs/methods/matrix.md#determinant` (kind: definition).
///
/// # Further reading
///
/// [Determinants](https://en.wikipedia.org/wiki/Determinant) on English Wikipedia.
pub fn determinant<T: Float>(m: RayMatrix<T>) -> Result<T, Error> {
    check_matrix("m", m)?;
    value(m.a * m.d - m.b * m.c)
}

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod forms;
pub use forms::*;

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
