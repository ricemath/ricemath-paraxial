//! The Gaussian beam of one waist: the Rayleigh range, the beam radius, the curvature of the
//! wavefront, the Gouy phase, the far-field half-angle, and the waist from the beam at a plane.
//!
//! Status: planned. Row `GAUSSIAN-BEAM` writes this module and its test file
//! `tests/gaussian.rs`, and sets `status: implemented` in `spec/gaussian.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_range<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
//! pub fn beam_radius<T: Float>(waist_radius: T, rayleigh_range: T, z: T) -> Result<T, Error>
//! pub fn wavefront_curvature<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
//! pub fn gouy_phase<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
//! pub fn divergence_half_angle<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
//! pub fn waist_from_beam<T: Float>(beam_radius: T, curvature: T, wavelength: T, index: T) -> Result<Waist<T>, Error>
//! ```
//!
//! Model: the fundamental Gaussian beam in a medium of index `n`; `wavelength` is the vacuum
//! wavelength `lambda0`; radii are `1/e^2` intensity radii; `z` is the coordinate relative to the
//! waist along the beam. With `zR = pi n w0^2 / lambda0` and `q = z + i zR`:
//! `w(z) = w0 sqrt(1 + (z / zR)^2)`, the wavefront curvature `1 / R(z) = z / (z^2 + zR^2)` (0 at
//! the waist; positive after the waist), the Gouy phase `atan(z / zR)`, the paraxial far-field
//! half-angle `lambda0 / (pi n w0)` (only valid when it is small), and at a plane with the beam
//! radius `w` and the curvature `kappa`: `1 / q = kappa - i lambda0 / (pi n w^2)`; the waist
//! radius is `sqrt(lambda0 Im(q) / (pi n))` and its position (field `position` of
//! `crate::types::Waist`) is `-Re(q)`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`):
//! `waist_radius`, `wavelength`, `index`, `rayleigh_range`, `beam_radius` finite and greater
//! than 0 (`check_positive`); `z` and `curvature` finite (`check_finite`). A result that is not
//! finite gives `Error::NoValue` (`crate::error::value`; `crate::error::fields` for a waist).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::PI * index`:
//!
//! ```text
//! rayleigh_range:        (k * w0) * (w0 / wavelength)
//! beam_radius:           w0 * T::ONE.hypot(z / zr)
//! wavefront_curvature:   h = z.hypot(zr); (z / h) / h
//! gouy_phase:            z.atan2(zr)
//! divergence_half_angle: wavelength / (k * w0)
//! waist_from_beam:       b = (wavelength / (k * w)) / w;  h = curvature.hypot(b)
//!                        zq = (curvature / h) / h;  zr = (b / h) / h
//!                        radius = (wavelength / k).sqrt() * zr.sqrt();  position = -zq
//! ```
//!
//! The textbook forms fail the fixture bounds in `f32`: `sqrt(1 + (z / zR)^2)` overflows at
//! `z / zR = 1e20`; `z / (z^2 + zR^2)` overflows at `z = 1e25` and gives `0 / 0` at
//! `z = zR = 1e-25`; `kappa^2 + b^2` overflows at `kappa = 1e33` (and in `f64` at `1e293`).
