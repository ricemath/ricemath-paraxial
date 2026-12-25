//! The shared types of the function modules: the ray transfer matrix, the paraxial ray, a
//! complex number for the beam parameter `q`, and the structured results.
//!
//! Design point C5 (`PLAN.md`). The seed defines them, so that the function rows and the
//! crate root share one definition. The types hold data only; each function does its
//! arithmetic by the steps of its module doc.
//!
//! Conventions of the crate (design point C2): light travels in the direction of increasing
//! `z`. A ray is its height `y` above the axis and its slope `u = dy/dz` in the medium (not the
//! reduced slope `n u`), so the matrix of a system from a medium of index `n1` to a medium of
//! index `n2` has the determinant `n1 / n2`.

use crate::float::Float;

/// A ray transfer (ABCD) matrix `[[a, b], [c, d]]` that maps the ray `(y, u)` at the input
/// plane to `(a y + b u, c y + d u)` at the output plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayMatrix<T> {
    /// The element `A` (the height per height).
    pub a: T,
    /// The element `B` (the height per slope, a length).
    pub b: T,
    /// The element `C` (the slope per height, 1 per length).
    pub c: T,
    /// The element `D` (the slope per slope).
    pub d: T,
}

impl<T> RayMatrix<T> {
    /// Builds a ray matrix from four entries.
    /// Use it when the matrix entries are already known.
    ///
    /// The matrix `[[a, b], [c, d]]`.
    ///
    /// # Usage
    /// Supply ABCD elements in the height/slope convention. `b` has units of length,
    /// `c` inverse length; `a` and `d` are dimensionless. No validation is performed.
    ///
    /// # Examples
    /// ```
    /// use ricemath_paraxial::RayMatrix;
    /// let m = RayMatrix::new(1.0_f64, 0.5, 0.0, 1.0);
    /// assert!((m.b - 0.5).abs() < 1e-15);
    /// ```
    ///
    /// # See also
    /// [`RayMatrix::identity`] constructs a system of zero length;
    /// [`crate::compose`] multiplies matrices.
    ///
    /// # Further reading
    ///
    /// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
    #[must_use]
    pub const fn new(a: T, b: T, c: T, d: T) -> Self {
        Self { a, b, c, d }
    }
}

impl<T: Float> RayMatrix<T> {
    /// Builds a ray matrix that leaves every ray unchanged.
    /// Use it for an empty optical system or the start of a matrix product.
    ///
    /// The identity matrix (a system of zero length).
    ///
    /// # Usage
    ///
    /// Use it for a system with no element, or as the start of a product built in a loop; for a given
    /// set of elements use [`system_matrix`](crate::system_matrix), for free space
    /// [`propagation`](crate::propagation). It takes no input, so it has no unit or range limit.
    /// It works for `f32` and `f64`; name the type when nothing else fixes it.
    /// Common mistake: an all-zero matrix as "no element".
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_paraxial::{Ray, RayMatrix, trace_ray};
    /// // The identity leaves a ray as it is.
    /// let r = trace_ray(RayMatrix::<f64>::identity(), Ray::new(0.002, -0.01))?;
    /// assert_eq!((r.height, r.slope), (0.002, -0.01));
    /// # Ok::<(), ricemath_paraxial::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`RayMatrix::new`]: a matrix from its four elements.
    /// - [`system_matrix`](crate::system_matrix): gives the identity for an empty slice.
    /// - [`compose`](crate::compose): the product of two matrices.
    ///
    /// # References
    /// Method: `docs/methods/types.md#raymatrixidentity` (kind: definition).
    ///
    /// # Further reading
    ///
    /// [Identity matrices](https://en.wikipedia.org/wiki/Identity_matrix) on English Wikipedia.
    #[must_use]
    pub fn identity() -> Self {
        Self::new(T::ONE, T::ZERO, T::ZERO, T::ONE)
    }
}

/// A paraxial ray: its height above the axis and its slope `dy/dz` in the medium.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray<T> {
    /// The height `y` (a length).
    pub height: T,
    /// The slope `u = dy/dz` (a ratio; the paraxial angle in radians).
    pub slope: T,
}

impl<T> Ray<T> {
    /// Builds a ray from its height and slope.
    /// Use it to supply an input ray for tracing.
    ///
    /// The ray with this height and slope.
    ///
    /// # Usage
    /// Supply height in the system's length unit and slope `dy/dz` in the medium.
    /// The slope is dimensionless and should be small for paraxial optics.
    /// No validation is performed.
    ///
    /// # Examples
    /// ```
    /// use ricemath_paraxial::Ray;
    /// let ray = Ray::new(0.002_f64, 0.01);
    /// assert!((ray.height - 0.002).abs() < 1e-15);
    /// ```
    ///
    /// # See also
    /// [`crate::trace_ray`] propagates a ray through a matrix.
    ///
    /// # Further reading
    ///
    /// [Ray optics](https://en.wikipedia.org/wiki/Geometrical_optics) on English Wikipedia.
    #[must_use]
    pub const fn new(height: T, slope: T) -> Self {
        Self { height, slope }
    }
}

/// A complex number `re + i im` (the beam parameter `q = z + i zR`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T> Complex<T> {
    /// Builds a complex number from its real and imaginary parts.
    /// Use it to supply a Gaussian beam parameter.
    ///
    /// The complex number `re + i im`.
    ///
    /// # Usage
    /// Supply real and imaginary components. For a beam parameter `q`, both have
    /// length units and the imaginary component must be positive.
    /// This constructor performs no validation.
    ///
    /// # Examples
    /// ```
    /// use ricemath_paraxial::Complex;
    /// let q = Complex::new(0.0_f64, 0.5);
    /// assert!((q.im - 0.5).abs() < 1e-15);
    /// ```
    ///
    /// # See also
    /// [`crate::transform_q`] propagates a beam parameter through a matrix.
    ///
    /// # Further reading
    ///
    /// [Complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) on English Wikipedia.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }
}

/// The waist of a Gaussian beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waist<T> {
    /// The waist radius `w0` (the `1/e^2` intensity radius, a length).
    pub radius: T,
    /// The coordinate of the waist relative to the reference plane, along the direction of
    /// propagation: negative when the waist lies before the plane.
    pub position: T,
}

impl<T> Waist<T> {
    /// Builds a beam waist value from its radius and signed position.
    /// Use it to describe the narrowest part of a Gaussian beam.
    ///
    /// The waist with this radius and position.
    ///
    /// # Usage
    /// Supply the positive `1/e^2` intensity radius and signed position relative
    /// to the reference plane, in the same length unit. Negative positions lie
    /// before the plane. This constructor performs no validation.
    ///
    /// # Examples
    /// ```
    /// use ricemath_paraxial::Waist;
    /// let waist = Waist::new(0.001_f64, -0.5);
    /// assert!((waist.position + 0.5).abs() < 1e-15);
    /// ```
    ///
    /// # See also
    /// [`crate::waist_after_system`] propagates a waist through an optical system.
    ///
    /// # Further reading
    ///
    /// [Gaussian beams](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
    #[must_use]
    pub const fn new(radius: T, position: T) -> Self {
        Self { radius, position }
    }
}

/// The image of a thin lens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image<T> {
    /// The image distance `s'` behind the lens (negative for a virtual image).
    pub distance: T,
    /// The transverse magnification `m = -s'/s`.
    pub magnification: T,
}

/// The cardinal points of a system. The front points are coordinates relative to the input
/// plane, the back points coordinates relative to the output plane, both along the direction
/// of propagation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardinalPoints<T> {
    /// The power `P` (1 per length): the front focal length is `n1 / P`, the back focal length
    /// `n2 / P`.
    pub power: T,
    /// The front focal point `F`.
    pub front_focal_point: T,
    /// The back focal point `F'`.
    pub back_focal_point: T,
    /// The front principal point `H`.
    pub front_principal_point: T,
    /// The back principal point `H'`.
    pub back_principal_point: T,
    /// The front nodal point `N`.
    pub front_nodal_point: T,
    /// The back nodal point `N'`.
    pub back_nodal_point: T,
}

/// The five Seidel sums of one surface (or the sum over the surfaces of a system).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeidelSums<T> {
    /// `S_I`, spherical aberration.
    pub spherical: T,
    /// `S_II`, coma.
    pub coma: T,
    /// `S_III`, astigmatism.
    pub astigmatism: T,
    /// `S_IV`, the Petzval curvature of field.
    pub petzval: T,
    /// `S_V`, distortion.
    pub distortion: T,
}

#[cfg(test)]
mod tests {
    use super::{Complex, Ray, RayMatrix, Waist};

    #[test]
    fn constructors() {
        let m = RayMatrix::new(1.5_f64, -2.0, 0.25, 1.0);
        assert!(m.a.to_bits() == 1.5_f64.to_bits() && m.c.to_bits() == 0.25_f64.to_bits());
        assert_eq!(
            RayMatrix::<f32>::identity(),
            RayMatrix::new(1.0, 0.0, 0.0, 1.0)
        );
        assert_eq!(
            Ray::new(1.0_f32, 0.5),
            Ray {
                height: 1.0,
                slope: 0.5
            }
        );
        assert_eq!(Complex::new(1.0_f64, -2.0), Complex { re: 1.0, im: -2.0 });
        assert_eq!(
            Waist::new(1e-3_f64, -0.5),
            Waist {
                radius: 1e-3,
                position: -0.5
            }
        );
    }
}
