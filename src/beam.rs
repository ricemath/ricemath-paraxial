//! The q law of a Gaussian beam through a system: the transform of the beam parameter `q` by a
//! ray transfer matrix, and the waist after a system.
//!
//! Status: planned. Row `Q-PARAMETER-LAW` writes this module and its test file `tests/beam.rs`,
//! and sets `status: implemented` in `spec/beam.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn transform_q<T: Float>(m: RayMatrix<T>, q: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn waist_after_system<T: Float>(m: RayMatrix<T>, waist: Waist<T>, wavelength: T, index_in: T, index_out: T) -> Result<Waist<T>, Error>
//! ```
//!
//! Model: `q = z + i zR` with `z` the coordinate of the plane relative to the waist and
//! `zR = pi n w0^2 / lambda0` in the medium of index `n` (`wavelength` is the vacuum
//! wavelength). The matrix is the non-reduced matrix of the crate (`crate::types`), so the
//! q law is `q' = (A q + B) / (C q + D)` also when the index changes. `waist_after_system`
//! takes the input waist (its `position` relative to the input plane, negative when the waist
//! lies before the plane), forms `q1 = -position + i zR1`, applies the q law and gives the
//! output waist: radius `sqrt(lambda0 Im(q2) / (pi n_out))`, position `-Re(q2)` relative to
//! the output plane.
//!
//! Inputs, checked first in the order of the arguments: `m` each element finite
//! (`crate::error::check_matrix`, name `"m"`); `q` both parts finite and `q.im > 0`, else
//! `Error::InvalidInput` `"q"`; `waist` radius finite and greater than 0 and position finite,
//! else `"waist"`; `wavelength`, `index_in`, `index_out` finite and greater than 0
//! (`check_positive`). `C q + D = 0` gives `Error::NoValue`; `Im(q2) <= 0` (a matrix with a
//! negative determinant) gives `Error::NoValue`; a result with a part that is not finite gives
//! `Error::NoValue` (`crate::error::fields`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Write one private helper for the q law:
//!
//! ```text
//! nr = m.a * q.re + m.b;  ni = m.a * q.im;  dr = m.c * q.re + m.d;  di = m.c * q.im
//! if dr == 0 and di == 0: NoValue
//! Smith's division (nr + i ni) / (dr + i di):
//!   if |dr| >= |di|: r = di / dr; t = dr + di * r; re = (nr + ni * r) / t; im = (ni - nr * r) / t
//!   else:            r = dr / di; t = dr * r + di; re = (nr * r + ni) / t; im = (ni * r - nr) / t
//! waist_after_system:
//!   zr1 = ((T::PI * index_in) * w0) * (w0 / wavelength);  q2 = law(m, (-position, zr1))
//!   radius = (wavelength / (T::PI * index_out)).sqrt() * q2.im.sqrt();  position = -q2.re
//! ```
//!
//! The textbook division `(nr dr + ni di) / (dr^2 + di^2)` overflows in `f32` for the fixture
//! rows with `q = 1e20 + 1e20 i`.
