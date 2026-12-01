//! The two-mirror resonator: the g parameter, the waist of the fundamental mode and its
//! position, the spot radii on the mirrors, and the Gouy phase of one pass.
//!
//! Status: planned. Row `TWO-MIRROR-CAVITY` writes this module and its test file
//! `tests/cavity.rs`, and sets `status: implemented` in `spec/cavity.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn g_parameter<T: Float>(length: T, curvature: T) -> Result<T, Error>
//! pub fn cavity_waist<T: Float>(length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Result<Waist<T>, Error>
//! pub fn mirror_spot_radii<T: Float>(length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Result<(T, T), Error>
//! pub fn gouy_phase_one_pass<T: Float>(length: T, curvature_1: T, curvature_2: T) -> Result<T, Error>
//! ```
//!
//! Model: two spherical mirrors at the distance `length` in a medium of index 1 (for another
//! medium the caller gives `lambda0 / n` as the wavelength). A curvature is `1 / R`, positive for
//! a concave mirror, 0 for a flat mirror. `g = 1 - L c`. The cavity is stable when
//! `0 < g1 g2 < 1` (strict: the edges give `Error::NoValue`), and also when `g1 = g2 = 0`
//! exactly (the symmetric confocal cavity, taken as the limit along `g1 = g2`:
//! `w0 = sqrt(lambda L / (2 pi))` at `L / 2`, both spot radii `sqrt(lambda L / pi)`, Gouy phase
//! `pi / 2`). Then
//! `w0^4 = (lambda L / pi)^2 g1 g2 (1 - g1 g2) / (g1 + g2 - 2 g1 g2)^2`, the waist lies at
//! `z1 = L g2 (1 - g1) / (g1 + g2 - 2 g1 g2)` from mirror 1 towards mirror 2 (field `position`
//! of `crate::types::Waist`; negative behind mirror 1), the spot radii are
//! `w1^4 = (lambda L / pi)^2 g2 / (g1 (1 - g1 g2))` and `w2` with 1 and 2 exchanged, and the
//! Gouy phase of one pass is `acos(+-sqrt(g1 g2))` in `[0, pi]`, with the sign of `g1`.
//!
//! Inputs, checked first in the order of the arguments: `length` and `wavelength` finite and
//! greater than 0 (`check_positive`); `curvature`, `curvature_1`, `curvature_2` finite
//! (`check_finite`). An unstable cavity gives `Error::NoValue`; a result that is not finite
//! gives `Error::NoValue` (`crate::error::value`, `crate::error::fields`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Write one private helper for the shared terms; never form
//! `1 - g1 g2` from `g1 g2` (it cancels for nearly flat mirrors):
//!
//! ```text
//! g_parameter:  T::ONE - length * curvature
//! helper:       u1 = length * c1; u2 = length * c2; g1 = 1 - u1; g2 = 1 - u2; p = g1 * g2
//!               s = u1 + u2; m = u1 * u2; q = s - m  (= 1 - g1 g2); den = s - (m + m)
//!               stable when p > 0 and q > 0, or g1 == 0 and g2 == 0 (confocal); else NoValue
//! confocal:     radius = (((wavelength * length) / T::PI) * T::HALF).sqrt(); position = length * T::HALF
//!               spots = ((wavelength * length) / T::PI).sqrt() (both); the Gouy phase needs no branch
//! cavity_waist: radius = (((wavelength * length) / T::PI) * ((p.sqrt() * q.sqrt()) / den.abs())).sqrt()
//!               position = (length * (g2 * u1)) / den
//! mirror_spot_radii: k = (wavelength * length) / T::PI
//!               (k * (g2 / (g1 * q)).sqrt()).sqrt(), (k * (g1 / (g2 * q)).sqrt()).sqrt()
//! gouy_phase_one_pass: s = p.sqrt(), negated when g1 < 0; q.sqrt().atan2(s)
//! ```
//!
//! The textbook forms fail the fixture bounds: with `c1 = c2 = 1e-9` and `L = 1` the term
//! `1 - g1 g2` loses half of the `f64` digits, and `acos(sqrt(g1 g2))` near 1 loses more.
