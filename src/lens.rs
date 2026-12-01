//! Lenses: the matrix and the focal length of a thick lens, and the image of a thin lens.
//!
//! Status: planned. Row `THICK-AND-THIN-LENS` writes this module and its test file
//! `tests/lens.rs`, and sets `status: implemented` in `spec/lens.yaml`. Nothing else is in this
//! file yet.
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
