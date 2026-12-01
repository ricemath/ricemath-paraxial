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
//! the sums over its surfaces (a caller adds the fields). With this sign rule the transverse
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
