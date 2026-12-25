//! The Seidel (third-order) aberration sums of one spherical refracting surface from the
//! paraxial marginal and chief rays.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn surface_seidel<T: Float>(curvature: T, index_before: T, index_after: T, marginal: Ray<T>, chief: Ray<T>) -> Result<SeidelSums<T>, Error>
//! ```
//!
//! Model: a spherical surface of curvature `c` from the index `n` to the index `n'`; the
//! paraxial marginal ray `(h, u)` and chief ray `(hbar, ubar)` at the surface, slopes before
//! the surface (the rays of `crate::matrix::trace_ray`). The refraction invariants
//! `A = n (h c + u)`, `Abar = n (hbar c + ubar)`, the Lagrange invariant `H = h Abar - hbar A`,
//! `d(1/n) = 1/n' - 1/n`, `d(1/n^2) = 1/n'^2 - 1/n^2`, `d(u/n) = u'/n' - u/n` with the refracted
//! slope `u' = A / n' - h c`. Then `S_I = -A^2 h d(u/n)`, `S_II = -A Abar h d(u/n)`,
//! `S_III = -Abar^2 h d(u/n)`, `S_IV = -H^2 c d(1/n)`, and, with no division by `A`,
//! `S_V = Abar hbar c (2 h Abar - hbar A) d(1/n) - Abar^3 h d(1/n^2)`. The sums of a system are
//! the sums over its surfaces (see [`system_seidel`]). With this sign rule the transverse
//! spherical aberration of the marginal ray in the paraxial image plane is
//! `S_I / (2 n' u')` (checked by the exact ray trace of the oracle).
//!
//! Inputs, checked first in the order of the arguments: `curvature` finite (`check_finite`);
//! `index_before`, `index_after` finite and greater than 0 (`check_positive`); `marginal`,
//! `chief` height and slope finite (`crate::error::check_ray`). A result with a field that is
//! not finite gives `Error::NoValue` (`crate::error::fields`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! a = n * (h * c + u); ab = n * (hb * c + ub); nn = n * n2
//! dn = (n - n2) / nn; dn2 = ((n - n2) * (n + n2)) / (nn * nn); du = a * dn2 - (h * c) * dn
//! lag = ab * h - a * hb; hab = h * ab
//! spherical = -(a * a * h * du); coma = -(a * ab * h * du); astigmatism = -(ab * ab * h * du)
//! petzval = -(lag * lag * c * dn)
//! distortion = ab * hb * c * ((hab + hab) - hb * a) * dn - ab * ab * ab * h * dn2
//! ```
//!
//! The textbook form `S_V = (Abar / A)(S_III + S_IV)` divides by 0 for a marginal ray through
//! the centre of curvature (`A = 0`; fixture rows with `u = -h c`).

use crate::Error;
use crate::error::{check_finite, check_positive, check_ray, fields};
use crate::float::Float;
use crate::types::{Ray, SeidelSums};

pub use crate::seidel_u::{
    best_form_shape_propagate, best_form_shape_u, stop_shift_seidel_propagate, stop_shift_seidel_u,
    surface_seidel_propagate, surface_seidel_u, thin_lens_seidel_propagate, thin_lens_seidel_u,
};

/// Computes five measures of image error from one spherical refracting surface.
/// Use it to assess third-order aberrations from known marginal and chief rays.
///
/// Returns the five Seidel sums of a spherical refracting surface.
///
/// With `A = n (h c + u)`, `Abar = n (hbar c + ubar)` and
/// `H = h Abar - hbar A`, the sums are `S_I = -A^2 h d(u/n)`,
/// `S_II = -A Abar h d(u/n)`, `S_III = -Abar^2 h d(u/n)`,
/// `S_IV = -H^2 c d(1/n)` and
/// `S_V = Abar hbar c (2 h Abar - hbar A) d(1/n) - Abar^3 h d(1/n^2)`.
/// Here `d` means the value after refraction minus the value before refraction.
/// The distortion formula remains defined when `A = 0`.
///
/// Curvature has units of inverse length; ray heights and all five sums have
/// units of length. Indices and slopes are dimensionless. Both rays are given
/// before refraction. Curvature, heights and slopes must be finite; both
/// indices must be finite and greater than zero.
///
/// # Usage
///
/// Use it for the third-order aberrations of one spherical surface; for a system, call it per
/// surface and add the fields. For first-order ray data only, use [`trace_ray`](crate::trace_ray).
/// `curvature` is `1 / R` (inverse length, finite); the indices are dimensionless, finite and
/// greater than 0; `marginal` and `chief` are finite heights (length) and slopes (no unit).
/// Common mistakes: giving the rays after refraction; swapping the marginal and the chief ray;
/// passing the radius `R` as the curvature or the reduced slope `n u` as the slope.
///
/// # Errors
///
/// - [`Error::InvalidInput`] for the first invalid argument in signature order: `"curvature"`
///   (not finite), `"index_before"` or `"index_after"` (not finite and greater than 0),
///   `"marginal"` or `"chief"` (height or slope not finite).
/// - [`Error::NoValue`] when any of the five sums is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{Ray, surface_seidel};
/// // Air to glass at radius 50; the chief ray crosses the axis at the surface.
/// let s = surface_seidel(0.02_f64, 1.0, 1.5, Ray::new(10.0, 0.0), Ray::new(0.0, 0.1))?;
/// // The Lagrange invariant is 1, so S_IV = -c (1/n' - 1/n) = 0.02 / 3.
/// assert!((s.petzval - 0.02 / 3.0).abs() < 1e-15);
/// // Stop-shift relation: S_II = (Abar / A) S_I, and Abar / A is 0.5 here.
/// assert!((s.coma - 0.5 * s.spherical).abs() < 1e-15);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
///
/// - [`curved_interface`](crate::curved_interface): the first-order matrix of the same surface.
/// - [`trace_ray`](crate::trace_ray): carries the two rays to the next surface.
/// - [`SeidelSums`]: the result type with the five fields.
///
/// # References
/// Method: `docs/methods/seidel.md#surface_seidel` (kind: textbook).
/// Source not complete yet: textbook relation; no source was read, locator missing.
/// - Welford, W. T. (1986). Aberrations of Optical Systems. Adam Hilger. Locator: missing; not
///   read.
///
/// # Further reading
///
/// [Optical aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn surface_seidel<T: Float>(
    curvature: T,
    index_before: T,
    index_after: T,
    marginal: Ray<T>,
    chief: Ray<T>,
) -> Result<SeidelSums<T>, Error> {
    check_finite("curvature", curvature)?;
    check_positive("index_before", index_before)?;
    check_positive("index_after", index_after)?;
    check_ray("marginal", marginal)?;
    check_ray("chief", chief)?;

    let c = curvature;
    let n = index_before;
    let n2 = index_after;
    let h = marginal.height;
    let u = marginal.slope;
    let hb = chief.height;
    let ub = chief.slope;
    let a = n * (h * c + u);
    let ab = n * (hb * c + ub);
    let nn = n * n2;
    let dn = (n - n2) / nn;
    let dn2 = ((n - n2) * (n + n2)) / (nn * nn);
    let du = a * dn2 - (h * c) * dn;
    let lag = ab * h - a * hb;
    let hab = h * ab;
    let sums = SeidelSums {
        spherical: -(a * a * h * du),
        coma: -(a * ab * h * du),
        astigmatism: -(ab * ab * h * du),
        petzval: -(lag * lag * c * dn),
        distortion: ab * hb * c * ((hab + hab) - hb * a) * dn - ab * ab * ab * h * dn2,
    };
    fields(&[
        sums.spherical,
        sums.coma,
        sums.astigmatism,
        sums.petzval,
        sums.distortion,
    ])?;
    Ok(sums)
}

/// Adds the five image-error measures across a sequence of refracting surfaces.
/// Use it to assess third-order aberrations of a complete system.
///
/// Sums the five surface Seidel coefficients in traversal order.
///
/// # Usage
/// For `s` surfaces, use `s + 1` indices and `s.saturating_sub(1)` gaps.
/// An empty system returns zeros. Rays start before surface 1; sum
/// [`surface_seidel`] in order, tracing with [`crate::matrix`]. Curvatures,
/// signed gaps and rays must be finite; indices must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs or lengths, in argument order;
/// [`Error::NoValue`] for non-finite sums, matrices or traced rays.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{Ray, seidel::system_seidel};
/// let s = system_seidel(&[], &[1.0_f64], &[], Ray::new(1.0, 0.0), Ray::new(0.0, 0.1))?;
/// assert!(s.spherical.abs() <= 0.0);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
/// [`surface_seidel`] computes one surface; [`stop_shift_seidel`] changes the chief ray.
///
/// # References
/// Method: `docs/methods/seidel.md#system_seidel` (kind: algorithm).
/// Source not complete yet: no source was read and no full derivation yet.
/// - Welford, W. T. (1986). Aberrations of Optical Systems. Adam Hilger. Locator: missing; not
///   read.
///
/// # Further reading
///
/// [Optical aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn system_seidel<T: Float>(
    curvatures: &[T],
    indices: &[T],
    gaps: &[T],
    marginal: Ray<T>,
    chief: Ray<T>,
) -> Result<SeidelSums<T>, Error> {
    use crate::error::invalid;
    use crate::matrix::{curved_interface, propagation, trace_ray};
    for &c in curvatures {
        check_finite("curvatures", c)?;
    }
    if indices.len().checked_sub(1) != Some(curvatures.len()) {
        return Err(invalid("indices", "expected s + 1 indices"));
    }
    for &n in indices {
        check_positive("indices", n)?;
    }
    if gaps.len() != curvatures.len().saturating_sub(1) {
        return Err(invalid("gaps", "expected s - 1 gaps, or none for s = 0"));
    }
    for &g in gaps {
        check_finite("gaps", g)?;
    }
    check_ray("marginal", marginal)?;
    check_ray("chief", chief)?;
    let mut total = SeidelSums {
        spherical: T::ZERO,
        coma: T::ZERO,
        astigmatism: T::ZERO,
        petzval: T::ZERO,
        distortion: T::ZERO,
    };
    let (mut marginal, mut chief) = (marginal, chief);
    let mut gaps = gaps.iter();
    let media = indices.iter().zip(indices.iter().skip(1));
    for (&c, (&n, &n2)) in curvatures.iter().zip(media) {
        let s = surface_seidel(c, n, n2, marginal, chief)?;
        total.spherical = total.spherical + s.spherical;
        total.coma = total.coma + s.coma;
        total.astigmatism = total.astigmatism + s.astigmatism;
        total.petzval = total.petzval + s.petzval;
        total.distortion = total.distortion + s.distortion;
        fields(&seidel_fields(total))?;
        if let Some(&gap) = gaps.next() {
            let interface = curved_interface(c, n, n2)?;
            let space = propagation(gap)?;
            marginal = trace_ray(space, trace_ray(interface, marginal)?)?;
            chief = trace_ray(space, trace_ray(interface, chief)?)?;
        }
    }
    Ok(total)
}

/// Adjusts five image-error measures when the chosen chief ray changes.
/// Use it to apply the specified stop shift without tracing every surface again.
///
/// Applies the stop shift `chief' = chief + e marginal` to Seidel sums.
///
/// # Usage
/// Use dimensionless `e` to add `e` times the marginal ray to the chief ray.
/// `S_I' = S_I`, `S_II' = S_II + e S_I`, `S_IV' = S_IV`,
/// `S_III' = S_III + 2 e S_II + e^2 S_I`, and
/// `S_V' = S_V + e (3 S_III + S_IV) + 3 e^2 S_II + e^3 S_I`.
///
/// # Errors
///
/// Returns [`Error::NoValue`] for non-finite input or output sums.
/// Returns [`Error::InvalidInput`] for non-finite `e`, after checking the sums.
///
/// # Examples
///
/// ```
/// use ricemath_paraxial::{SeidelSums, seidel::stop_shift_seidel};
/// let s = SeidelSums { spherical: 1.0_f64, coma: 0.0, astigmatism: 0.0,
///                      petzval: 0.0, distortion: 0.0 };
/// assert!((stop_shift_seidel(s, 2.0)?.distortion - 8.0).abs() < 1e-14);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
/// [`surface_seidel`] and [`system_seidel`] compute the original sums.
///
/// # References
/// Method: `docs/methods/seidel.md#stop_shift_seidel` (kind: textbook).
/// Source not complete yet: textbook relation; no source was read, locator missing.
/// - Welford, W. T. (1986). Aberrations of Optical Systems. Adam Hilger. Locator: missing; not
///   read.
///
/// # Further reading
///
/// [Optical aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn stop_shift_seidel<T: Float>(sums: SeidelSums<T>, e: T) -> Result<SeidelSums<T>, Error> {
    let s = sums;
    fields(&seidel_fields(s))?;
    check_finite("e", e)?;
    let three = T::TWO + T::ONE;
    let e2 = e * e;
    let shifted = SeidelSums {
        spherical: s.spherical,
        coma: s.coma + e * s.spherical,
        astigmatism: s.astigmatism + T::TWO * e * s.coma + e2 * s.spherical,
        petzval: s.petzval,
        distortion: s.distortion
            + e * (three * s.astigmatism + s.petzval)
            + three * e2 * s.coma
            + e2 * e * s.spherical,
    };
    fields(&seidel_fields(shifted))?;
    Ok(shifted)
}

fn seidel_fields<T>(s: SeidelSums<T>) -> [T; 5] {
    [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]
}

/// Computes five third-order image-error measures for a thin lens in air.
/// Use it when the aperture stop is at the lens.
///
/// Returns the Seidel sums of a thin lens in air, with its stop at the lens.
///
/// # Usage
/// `power` is inverse length, `lens_index` is greater than one,
/// `shape = (c1+c2)/(c1-c2)` and `position = (u+u')/(u-u')`.
/// `height` is the marginal height and `lagrange` is the crate invariant
/// `H = n (h ubar - hbar u)`. With this invariant the coma prefactor is positive.
/// All inputs must be finite and power must be nonzero. The five sums have
/// units of length; distortion is zero for this stop position.
///
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means a computed sum is not finite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::seidel::thin_lens_seidel;
/// let s = thin_lens_seidel(1.0_f64, 1.5, 0.0, 0.0, 1.0, 1.0)?;
/// assert!((s.petzval - 2.0 / 3.0).abs() < 1e-15);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
/// [`system_seidel`] traces surfaces; [`best_form_shape`] gives the stationary shape.
///
/// # References
/// Method: `docs/methods/seidel.md#thin_lens_seidel` (kind: textbook).
/// Source not complete yet: textbook relation; no source was read, locator missing.
/// - Welford, W. T. (1986). Aberrations of Optical Systems. Adam Hilger. Locator: missing; not
///   read.
///
/// # Further reading
///
/// [Optical aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn thin_lens_seidel<T: Float>(
    power: T,
    lens_index: T,
    shape: T,
    position: T,
    height: T,
    lagrange: T,
) -> Result<SeidelSums<T>, Error> {
    crate::error::check_non_zero("power", power)?;
    check_lens_index(lens_index)?;
    check_finite("shape", shape)?;
    check_finite("position", position)?;
    check_finite("height", height)?;
    check_finite("lagrange", lagrange)?;
    let n = lens_index;
    let d = n - T::ONE;
    let three = T::TWO + T::ONE;
    let four = T::TWO * T::TWO;
    let ratio = n / d;
    let hp = height * height * power;
    let bracket = ratio * ratio
        + (n + T::TWO) / (n * d * d) * shape * shape
        + four * (n + T::ONE) / (n * d) * shape * position
        + (three * n + T::TWO) / n * position * position;
    let sums = SeidelSums {
        spherical: hp * hp * power * (bracket / four),
        coma: hp
            * power
            * lagrange
            * T::HALF
            * ((n + T::ONE) / (n * d) * shape + (T::TWO * n + T::ONE) / n * position),
        astigmatism: lagrange * lagrange * power,
        petzval: lagrange * lagrange * power / n,
        distortion: T::ZERO,
    };
    fields(&seidel_fields(sums))?;
    Ok(sums)
}

/// Finds the prescribed stationary lens shape for a given glass index and conjugate factor.
/// Use it to choose a candidate thin-lens bending before checking aberrations.
///
/// Returns the prescribed stationary shape `-2 (n^2-1) Y / (n+2)`.
///
/// # Usage
/// This is the stationary shape of the spherical bracket (minimum spherical
/// aberration in the classical sense), for either sign of lens power.
/// It need not globally minimize the absolute spherical sum.
/// `lens_index` must exceed one; both inputs must be finite.
///
/// # Errors
/// [`Error::InvalidInput`] names the first invalid input in signature order.
/// [`Error::NoValue`] means the computed shape is not finite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::seidel::best_form_shape;
/// assert!((best_form_shape(1.5_f64, 1.0)? + 5.0 / 7.0).abs() < 1e-15);
/// # Ok::<(), ricemath_paraxial::Error>(())
/// ```
///
/// # See also
/// [`thin_lens_seidel`] evaluates the five sums at this shape.
///
/// # References
/// Method: `docs/methods/seidel.md#best_form_shape` (kind: textbook).
/// Source not complete yet: textbook relation; no source was read, locator missing.
/// - Welford, W. T. (1986). Aberrations of Optical Systems. Adam Hilger. Locator: missing; not
///   read.
///
/// # Further reading
///
/// [Optical aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn best_form_shape<T: Float>(lens_index: T, position: T) -> Result<T, Error> {
    check_lens_index(lens_index)?;
    check_finite("position", position)?;
    let n = lens_index;
    crate::error::value(-((n - T::ONE) * ((n + T::ONE) / (n + T::TWO)) * position) * T::TWO)
}

fn check_lens_index<T: Float>(n: T) -> Result<(), Error> {
    check_finite("lens_index", n)?;
    if n <= T::ONE {
        return Err(crate::error::invalid(
            "lens_index",
            "must be greater than 1",
        ));
    }
    Ok(())
}
