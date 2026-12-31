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

pub use crate::lens_u::{
    abbe_number_propagate, abbe_number_u, achromat_powers_propagate, achromat_powers_u,
    axial_colour_propagate, axial_colour_u, partial_dispersion_propagate, partial_dispersion_u,
    secondary_spectrum_propagate, secondary_spectrum_u, thick_lens_focal_length_propagate,
    thick_lens_focal_length_u, thick_lens_matrix_propagate, thick_lens_matrix_u,
    thin_lens_image_propagate, thin_lens_image_u,
};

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

/// Builds the ray matrix between the two outer vertices of a thick lens.
/// Use it when lens thickness affects ray travel.
///
/// The vertex matrix `[[1-t P1/n, t n0/n], [-P/n0, 1-t P2/n]]`, where
/// `P1=(n-n0)c1`, `P2=(n0-n)c2`, and `P=P1+P2-t P1 P2/n`.
///
/// # Usage
/// Build a vertex-to-vertex matrix for tracing; use [`thick_lens_focal_length`]
/// when only the effective focal length is needed.
/// Curvatures are finite inverse lengths, positive when the centre is after the
/// surface (zero is flat); `thickness` is finite and nonnegative in that length unit.
/// Dimensionless `lens_index` and `medium_index` must be finite and positive.
/// The matrix acts on height and slope in the medium, not reduced slope.
/// Do not pass surface radii in place of curvatures; zero power is allowed here.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `curvature_1` or `curvature_2`, nonfinite
/// or negative `thickness`, or nonfinite or nonpositive `lens_index` or `medium_index`.
/// [`Error::NoValue`] for a nonfinite matrix element.
///
/// # Examples
/// ```
/// use ricemath_paraxial::thick_lens_matrix;
/// let m = thick_lens_matrix(0.0_f64, 0.0, 0.75, 1.5, 1.0).unwrap(); // slab, centimetres
/// assert_eq!(m.b.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
/// [`thick_lens_focal_length`] gives focal length; [`crate::cardinal_points`] gives focal planes;
/// [`crate::thin_lens`] builds a matrix without thickness.
///
/// # References
/// Method: `docs/methods/lens.md#thick_lens_matrix` (kind: derived).
/// - Born, M.; Wolf, E. (1959). Principles of Optics. Locator: missing; not read.
///
/// # Further reading
///
/// [Lens geometry](https://en.wikipedia.org/wiki/Lens_(optics)) on English Wikipedia.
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

/// Finds the effective focal length of a thick lens.
/// Use it to summarize focusing strength while accounting for both surfaces and thickness.
///
/// The effective focal length `n0/P`, where `P=P1+P2-t P1 P2/n`,
/// `P1=(n-n0)c1`, and `P2=(n0-n)c2`.
///
/// # Usage
/// Find effective focal length; use [`thick_lens_matrix`] for tracing or
/// [`crate::cardinal_points`] for focal coordinates relative to the vertices.
/// Curvatures are finite inverse lengths, positive when the centre is after the
/// surface (zero is flat); `thickness` is finite and nonnegative in that length unit.
/// Dimensionless `lens_index` and `medium_index` must be finite and positive.
/// The result is a length, negative for a diverging lens; it is not the back focal
/// distance of a thick lens. An afocal lens has no finite focal length.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `curvature_1` or `curvature_2`, nonfinite
/// or negative `thickness`, or nonfinite or nonpositive `lens_index` or `medium_index`.
/// [`Error::NoValue`] for zero power (`P = 0`) or a nonfinite focal length.
///
/// # Examples
/// ```
/// use ricemath_paraxial::thick_lens_focal_length;
/// let f = thick_lens_focal_length(1.0_f64, -1.0, 0.0, 1.5, 1.0).unwrap(); // metres
/// assert_eq!(f.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
/// [`thick_lens_matrix`] gives the vertex matrix; [`crate::cardinal_points`] locates focal points;
/// [`thin_lens_image`] computes an image with a known focal length.
///
/// # References
/// Method: `docs/methods/lens.md#thick_lens_focal_length` (kind: derived).
/// - Born, M.; Wolf, E. (1959). Principles of Optics. Locator: missing; not read.
///
/// # Further reading
///
/// [Focal length](https://en.wikipedia.org/wiki/Focal_length) on English Wikipedia.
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

/// Finds where a thin lens forms an image and how large the image is relative to the object.
/// Use it for imaging when lens thickness can be neglected.
///
/// The thin lens image `s'=s f/(s-f)` and magnification `m=f/(f-s)`.
/// The distance uses a ratio form to avoid overflowing the product `s f`.
///
/// # Usage
/// Find image distance and magnification for a thin lens; use [`thick_lens_matrix`]
/// for a lens with thickness. `focal_length` must be finite and nonzero;
/// `object_distance` finite. All distances share one length unit; magnification has none.
/// A real object before the lens has positive object distance; a real image behind
/// it has positive image distance. At `object_distance = focal_length` the image is
/// at infinity. The ratio form avoids product overflow in `f32`; `f64` offers more range.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or zero `focal_length`, or nonfinite
/// `object_distance`. [`Error::NoValue`] for an image at infinity (`s = f`)
/// or a nonfinite image distance or magnification.
///
/// # Examples
/// ```
/// use ricemath_paraxial::thin_lens_image;
/// let image = thin_lens_image(0.5_f64, 1.0).unwrap(); // metres, object at twice f
/// assert_eq!(image.distance.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(image.magnification.to_bits(), (-1.0_f64).to_bits());
/// ```
///
/// # See also
/// [`crate::thin_lens`] builds a lens matrix; [`thick_lens_focal_length`] computes focal length.
///
/// # References
/// Method: `docs/methods/lens.md#thin_lens_image` (kind: derived).
/// - Born, M.; Wolf, E. (1959). Principles of Optics. Locator: missing; not read.
///
/// # Further reading
///
/// [Thin lenses](https://en.wikipedia.org/wiki/Thin_lens) on English Wikipedia.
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

/// Finds a glass's relative colour spread from three refractive indices.
/// Use it to describe dispersion with an Abbe number.
///
/// Abbe number `V = (n_d - 1)/(n_F - n_C)` from caller-supplied indices.
/// # Usage
/// Indices are positive and finite. Either dispersion sign is accepted; `index_d=1` gives zero.
/// # Units
/// All three indices are refractive indices without unit; the Abbe number has no unit.
/// # Precision
/// Evaluated in the caller type (`f32` or `f64`) with no `f64` intermediate.
/// # Errors
/// [`Error::InvalidInput`] for invalid indices or equal F/C indices (`index_c`).
/// [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_paraxial::lens::abbe_number;
/// assert_eq!(abbe_number(1.5_f64, 1.75, 1.25).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`partial_dispersion`], [`axial_colour`].
///
/// # References
/// Method: `docs/methods/lens.md#abbe_number` (kind: definition).
///
/// # Further reading
///
/// [Abbe number](https://en.wikipedia.org/wiki/Abbe_number) on English Wikipedia.
pub fn abbe_number<T: Float>(index_d: T, index_f: T, index_c: T) -> Result<T, Error> {
    check_positive("index_d", index_d)?;
    check_positive("index_f", index_f)?;
    check_positive("index_c", index_c)?;
    check_non_zero("index_c", index_f - index_c)?;
    value((index_d - T::ONE) / (index_f - index_c))
}

/// Compares index changes over two wavelength intervals.
/// Use it to describe relative colour spread beyond one Abbe number.
///
/// Relative partial dispersion `(n_short - n_long)/(n_F - n_C)`.
/// # Usage
/// Indices are positive and finite. Short/long may be equal; F/C must differ.
/// # Errors
/// [`Error::InvalidInput`] for invalid indices or equal F/C indices (`index_c`).
/// [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_paraxial::lens::partial_dispersion;
/// let p = partial_dispersion(1.75_f64, 1.25, 1.75, 1.25).unwrap();
/// assert_eq!(p.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`abbe_number`], [`secondary_spectrum`].
///
/// # References
/// Method: `docs/methods/lens.md#partial_dispersion` (kind: definition).
///
/// # Further reading
///
/// [Abbe number and dispersion](https://en.wikipedia.org/wiki/Abbe_number) on English Wikipedia.
pub fn partial_dispersion<T: Float>(
    index_short: T,
    index_long: T,
    index_f: T,
    index_c: T,
) -> Result<T, Error> {
    check_positive("index_short", index_short)?;
    check_positive("index_long", index_long)?;
    check_positive("index_f", index_f)?;
    check_positive("index_c", index_c)?;
    check_non_zero("index_c", index_f - index_c)?;
    value((index_short - index_long) / (index_f - index_c))
}

/// Estimates the separation of two colour foci for a thin lens.
/// Use it to assess first-order colour error from focal length and Abbe number.
///
/// First-order axial colour `f_C - f_F = f / V` of a thin lens.
/// # Usage
/// Inputs are finite and nonzero. The signed result uses the focal length unit.
/// # Errors
/// [`Error::InvalidInput`] for a nonfinite or zero argument.
/// [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_paraxial::lens::axial_colour;
/// assert_eq!(axial_colour(100.0_f64, 50.0).unwrap().to_bits(), 2.0_f64.to_bits());
/// ```
/// # See also
/// [`abbe_number`], [`achromat_powers`].
///
/// # References
/// Method: `docs/methods/lens.md#axial_colour` (kind: derived).
///
/// # Further reading
///
/// [Chromatic aberration](https://en.wikipedia.org/wiki/Chromatic_aberration) on English Wikipedia.
pub fn axial_colour<T: Float>(focal_length: T, abbe: T) -> Result<T, Error> {
    check_non_zero("focal_length", focal_length)?;
    check_non_zero("abbe", abbe)?;
    value(focal_length / abbe)
}

/// Splits a desired focusing strength between two touching lenses.
/// Use it to cancel first-order colour error with two materials.
///
/// Contact-doublet powers `(P V1/(V1-V2), -P V2/(V1-V2))`.
/// # Usage
/// Inputs are finite and nonzero. Power has inverse-length units; either Abbe sign is accepted.
/// The thin lenses are in contact. Their powers sum and cancel first-order axial colour.
/// # Errors
/// [`Error::InvalidInput`] for nonfinite/zero inputs or equal Abbe numbers (`abbe_2`).
/// [`Error::NoValue`] for a nonfinite component power.
/// # Examples
/// ```
/// use ricemath_paraxial::lens::achromat_powers;
/// let (p1, p2) = achromat_powers(1.0_f64, 60.0, 30.0).unwrap();
/// assert_eq!(p1.to_bits(), 2.0_f64.to_bits());
/// assert_eq!(p2.to_bits(), (-1.0_f64).to_bits());
/// ```
/// # See also
/// [`axial_colour`], [`secondary_spectrum`].
///
/// # References
/// Method: `docs/methods/lens.md#achromat_powers` (kind: derived).
///
/// # Further reading
///
/// [Achromatic lenses](https://en.wikipedia.org/wiki/Achromatic_lens) on English Wikipedia.
pub fn achromat_powers<T: Float>(power: T, abbe_1: T, abbe_2: T) -> Result<(T, T), Error> {
    check_non_zero("power", power)?;
    check_non_zero("abbe_1", abbe_1)?;
    check_non_zero("abbe_2", abbe_2)?;
    if (abbe_1 - abbe_2).abs() <= T::ZERO {
        return Err(crate::error::invalid("abbe_2", "must differ from abbe_1"));
    }
    let p1 = power * abbe_1 / (abbe_1 - abbe_2);
    let p2 = -power * abbe_2 / (abbe_1 - abbe_2);
    fields(&[p1, p2])?;
    Ok((p1, p2))
}

/// Estimates the remaining colour focus shift of a two-material contact achromat.
/// Use it after the primary colour error has been balanced.
///
/// Secondary spectrum `f (partial_1 - partial_2)/(V1 - V2)` of a contact achromat.
/// # Usage
/// Partial dispersions are finite; focal length and Abbe numbers are finite and nonzero.
/// The result uses the focal length unit. Equal partial dispersions give zero.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs, or equal Abbe numbers (`abbe_2`).
/// [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_paraxial::lens::secondary_spectrum;
/// assert_eq!(secondary_spectrum(120.0_f64, 0.75, 60.0, 0.25, 30.0).unwrap().to_bits(), 2.0_f64.to_bits());
/// ```
/// # See also
/// [`partial_dispersion`], [`achromat_powers`].
///
/// # References
/// Method: `docs/methods/lens.md#secondary_spectrum` (kind: derived).
///
/// # Further reading
///
/// [Achromatic lenses](https://en.wikipedia.org/wiki/Achromatic_lens) on English Wikipedia.
pub fn secondary_spectrum<T: Float>(
    focal_length: T,
    partial_1: T,
    abbe_1: T,
    partial_2: T,
    abbe_2: T,
) -> Result<T, Error> {
    check_non_zero("focal_length", focal_length)?;
    check_finite("partial_1", partial_1)?;
    check_non_zero("abbe_1", abbe_1)?;
    check_finite("partial_2", partial_2)?;
    check_non_zero("abbe_2", abbe_2)?;
    if (abbe_1 - abbe_2).abs() <= T::ZERO {
        return Err(crate::error::invalid("abbe_2", "must differ from abbe_1"));
    }
    value(focal_length * (partial_1 - partial_2) / (abbe_1 - abbe_2))
}

#[rustfmt::skip]
#[path = "generated/lens.rs"]
mod forms;
pub use forms::*;
