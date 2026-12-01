//! The cardinal points of a system from its ray transfer matrix: the power, the focal points,
//! the principal points and the nodal points.
//!
//! Status: planned. Row `CARDINAL-POINTS` writes this module and its test file
//! `tests/cardinal.rs`, and sets `status: implemented` in `spec/cardinal.yaml`. Nothing else is
//! in this file yet.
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
