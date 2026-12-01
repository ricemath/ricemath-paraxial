//! The Seidel (third-order) aberration sums of one spherical refracting surface from the
//! paraxial marginal and chief rays.
//!
//! Status: planned. Row `SEIDEL-SURFACE-SUMS` writes this module and its test file
//! `tests/seidel.rs`, and sets `status: implemented` in `spec/seidel.yaml`. Nothing else is in
//! this file yet.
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
