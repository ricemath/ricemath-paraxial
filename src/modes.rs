//! The complex field and the intensity of Hermite-Gauss and Laguerre-Gauss laser modes, and of an
//! elliptical Gaussian beam.
//!
//! Sign rule: the field is written with the time factor `exp(-i k z)` and the plane-wave factor
//! left out. The transverse phase is `exp(-i k r^2 / (2 R))` and the Gouy phase is
//! `exp(+i (order) atan(z / zR))`. This is the same sign as the crate: [`crate::gouy_phase`] and
//! the `gouy_phase_*` functions of [`crate::gaussian`] give `+atan(z / zR)`, and
//! [`crate::wavefront_curvature`] gives `1/R = z / (z^2 + zR^2)`, positive after the waist.
//!
//! The field is normalised to a total power of 1 over the transverse plane (units: length^-1).
//! A field is returned as `(re, im)`: no complex type is needed. All lengths (`x`, `y`, `z`,
//! `r`, waist radii, wavelength) share one unit; `wavelength` is the vacuum value; angles are in
//! radians. The inner calculation runs in `f64` through `libm` for both float types, so the
//! result is the same on every platform. The functions allocate nothing: the polynomials are
//! summed by a recurrence on the normalised functions, so orders up to 10000 do not overflow.
//!
//! Left out: `_u` and `_propagate` versions (the field oscillates with a phase of many radians, so
//! a first-order rule over the inputs says little) and a separate `_f32` name (every function
//! takes `f32` and `f64`).

use crate::error::{Error, check_finite, check_positive, fields, invalid, no_value};
use crate::float::Float;

/// The largest order accepted for `l`, `m`, `p` and `|l|`.
pub const MAX_ORDER: u32 = 10_000;

/// Beam parameters at `z`: radius, `1/R`, Rayleigh range and `k` (all `f64`).
struct Beam {
    w: f64,
    curv: f64,
    psi: f64,
    k: f64,
}

fn beam(w0: f64, wavelength: f64, index: f64, z: f64) -> Result<Beam, Error> {
    let zr = core::f64::consts::PI * index * w0 * (w0 / wavelength);
    if !zr.is_finite() || zr <= 0.0 {
        return Err(no_value(
            "the Rayleigh range is not a finite positive value",
        ));
    }
    let h = libm::hypot(z, zr);
    Ok(Beam {
        w: w0 * libm::hypot(1.0, z / zr),
        curv: (z / h) / h,
        psi: libm::atan2(z, zr),
        k: 2.0 * core::f64::consts::PI * index / wavelength,
    })
}

fn check_order(name: &'static str, order: u32) -> Result<(), Error> {
    if order > MAX_ORDER {
        Err(invalid(name, "must not be greater than MAX_ORDER (10000)"))
    } else {
        Ok(())
    }
}

/// `(2/pi)^(1/4) / sqrt(2^j j!) H_j(s) exp(-s^2/2)` for `j = 0..=order`, last value.
fn hermite_normalised(order: u32, s: f64) -> f64 {
    let mut f0 = libm::pow(2.0 / core::f64::consts::PI, 0.25) * libm::exp(-0.5 * s * s);
    if order == 0 {
        return f0;
    }
    let mut f1 = core::f64::consts::SQRT_2 * s * f0;
    for j in 1..order {
        let jf = f64::from(j);
        let next = libm::sqrt(2.0 / (jf + 1.0)) * s * f1 - libm::sqrt(jf / (jf + 1.0)) * f0;
        f0 = f1;
        f1 = next;
    }
    f1
}

/// `sqrt(p!/(p+a)!) t^(a/2) exp(-t/2) L_p^a(t)`.
fn laguerre_normalised(p: u32, a: u32, t: f64) -> f64 {
    let mut g0 = if a == 0 {
        libm::exp(-0.5 * t)
    } else if t > 0.0 {
        let mut e = -0.5 * t;
        for k in 1..=a {
            e += 0.5 * libm::log(t / f64::from(k));
        }
        libm::exp(e)
    } else {
        0.0
    };
    if p == 0 {
        return g0;
    }
    let af = f64::from(a);
    let mut g1 = (1.0 + af - t) * g0 / libm::sqrt(1.0 + af);
    for n in 1..p {
        let nf = f64::from(n);
        let next = ((2.0 * nf + 1.0 + af - t) * g1 - libm::sqrt(nf * (nf + af)) * g0)
            / libm::sqrt((nf + 1.0) * (nf + 1.0 + af));
        g0 = g1;
        g1 = next;
    }
    g1
}

fn to_pair<T: Float>(magnitude: f64, phase: f64) -> Result<(T, T), Error> {
    let re = T::from_f64(magnitude * libm::cos(phase));
    let im = T::from_f64(magnitude * libm::sin(phase));
    fields(&[re, im])?;
    Ok((re, im))
}

fn hg_parts<T: Float>(
    (l, m): (u32, u32),
    (x, y, z): (T, T, T),
    (waist_radius, wavelength, index): (T, T, T),
) -> Result<(f64, f64), Error> {
    check_order("l", l)?;
    check_order("m", m)?;
    check_finite("x", x)?;
    check_finite("y", y)?;
    check_finite("z", z)?;
    check_positive("waist_radius", waist_radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let (x, y) = (x.to_f64(), y.to_f64());
    let b = beam(
        waist_radius.to_f64(),
        wavelength.to_f64(),
        index.to_f64(),
        z.to_f64(),
    )?;
    let s = core::f64::consts::SQRT_2 / b.w;
    let mag = hermite_normalised(l, s * x) * hermite_normalised(m, s * y) / b.w;
    let phase = -0.5 * b.k * (x * x + y * y) * b.curv + f64::from(l + m + 1) * b.psi;
    Ok((mag, phase))
}

/// Finds the light field of a Hermite-Gauss laser mode at one point, with phase.
/// Use it to compute overlaps, profiles and interference of a mode with a known order.
///
/// Returns `(re, im)` of `u = N_l N_m / w H_l(sqrt(2) x / w) H_m(sqrt(2) y / w)
/// exp(-(x^2 + y^2) / w^2) exp(-i k (x^2 + y^2) / (2 R)) exp(i (l + m + 1) atan(z / zR))`.
///
/// # Usage
/// `x`, `y` are transverse offsets, `z` is measured from the waist; `waist_radius` is the `1/e^2`
/// intensity radius of the order-0 beam; `wavelength` is the vacuum value; `index` is
/// dimensionless. All lengths share one unit; the result has the inverse of that unit. The sign
/// rule is in the module docs.
///
/// # Errors
/// [`Error::InvalidInput`] (named) for `l` or `m` above [`MAX_ORDER`], a nonfinite `x`, `y` or
/// `z`, or a nonfinite or nonpositive `waist_radius`, `wavelength` or `index`;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::hermite_gauss_amplitude;
/// let (re, im) = hermite_gauss_amplitude(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
/// assert!((re - (2.0 / core::f64::consts::PI).sqrt() / 1e-3).abs() <= 1e-9 * re);
/// assert_eq!(im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
/// [`hermite_gauss_intensity`], [`laguerre_gauss_amplitude`],
/// [`crate::gaussian::gouy_phase_hermite_gauss`].
///
/// # References
/// Method: `docs/methods/modes.md#hermite_gauss_amplitude` (kind: published).
/// Source not complete yet: only a web page (licence CC BY-SA), not an accepted source of the
/// owner decision of 2026-12-25; needs a paper that was read.
/// - Wikipedia contributors (2026). Gaussian beam.
///   <https://en.wikipedia.org/wiki/Gaussian_beam> Locator: sections Hermite-Gaussian modes and
///   Laguerre-Gaussian modes; read through taskrow2026modes.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn hermite_gauss_amplitude<T: Float>(
    l: u32,
    m: u32,
    x: T,
    y: T,
    z: T,
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<(T, T), Error> {
    let (mag, phase) = hg_parts((l, m), (x, y, z), (waist_radius, wavelength, index))?;
    to_pair(mag, phase)
}

/// Finds how bright a Hermite-Gauss laser mode is at one point.
/// Use it to plot or integrate a profile when the phase does not matter.
///
/// # Usage
/// Same inputs as [`hermite_gauss_amplitude`]. The result has the unit length^-2.
///
/// # Errors
/// As [`hermite_gauss_amplitude`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::hermite_gauss_intensity;
/// let i = hermite_gauss_intensity(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
/// assert!((i - 2.0 / core::f64::consts::PI / 1e-6).abs() <= 1e-9 * i);
/// ```
///
/// # See also
/// [`hermite_gauss_amplitude`].
///
/// # References
/// Method: `docs/methods/modes.md#hermite_gauss_intensity` (kind: published).
/// Source not complete yet: only a web page (licence CC BY-SA), not an accepted source of the
/// owner decision of 2026-12-25; needs a paper that was read.
/// - Wikipedia contributors (2026). Gaussian beam.
///   <https://en.wikipedia.org/wiki/Gaussian_beam> Locator: sections Hermite-Gaussian modes and
///   Laguerre-Gaussian modes; read through taskrow2026modes.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn hermite_gauss_intensity<T: Float>(
    l: u32,
    m: u32,
    x: T,
    y: T,
    z: T,
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<T, Error> {
    let (mag, _) = hg_parts((l, m), (x, y, z), (waist_radius, wavelength, index))?;
    let v = T::from_f64(mag * mag);
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

fn lg_parts<T: Float>(
    (p, l): (u32, i32),
    (r, phi, z): (T, T, T),
    (waist_radius, wavelength, index): (T, T, T),
) -> Result<(f64, f64), Error> {
    check_order("p", p)?;
    let a = l.unsigned_abs();
    check_order("l", a)?;
    check_finite("r", r)?;
    if r < T::ZERO {
        return Err(invalid("r", "must not be less than 0"));
    }
    check_finite("phi", phi)?;
    check_finite("z", z)?;
    check_positive("waist_radius", waist_radius)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let (r, phi) = (r.to_f64(), phi.to_f64());
    let b = beam(
        waist_radius.to_f64(),
        wavelength.to_f64(),
        index.to_f64(),
        z.to_f64(),
    )?;
    let t = 2.0 * (r / b.w) * (r / b.w);
    let mag = libm::sqrt(2.0 / core::f64::consts::PI) / b.w * laguerre_normalised(p, a, t);
    let phase = -0.5 * b.k * r * r * b.curv - f64::from(l) * phi
        + (2.0 * f64::from(p) + f64::from(a) + 1.0) * b.psi;
    Ok((mag, phase))
}

/// Finds the light field of a Laguerre-Gauss laser mode at one point, with phase.
/// Use it for beams with rings and a twist, for example a vortex beam.
///
/// Returns `(re, im)` of `u = C / w (r sqrt(2) / w)^|l| exp(-r^2 / w^2) L_p^|l|(2 r^2 / w^2)
/// exp(-i k r^2 / (2 R)) exp(-i l phi) exp(i (2 p + |l| + 1) atan(z / zR))`, with
/// `C = sqrt(2 p! / (pi (p + |l|)!))`.
///
/// # Usage
/// `r >= 0` is the radius and `phi` the angle in radians; `p` is the radial order and `l` the
/// signed azimuthal order. Other inputs and the sign rule as in [`hermite_gauss_amplitude`].
///
/// # Errors
/// [`Error::InvalidInput`] (named) for `p` or `|l|` above [`MAX_ORDER`], a nonfinite or negative
/// `r`, a nonfinite `phi` or `z`, or a nonfinite or nonpositive `waist_radius`, `wavelength` or
/// `index`; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::laguerre_gauss_amplitude;
/// let (re, im) = laguerre_gauss_amplitude(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
/// assert!((re - (2.0 / core::f64::consts::PI).sqrt() / 1e-3).abs() <= 1e-9 * re);
/// assert_eq!(im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
/// [`laguerre_gauss_intensity`], [`hermite_gauss_amplitude`],
/// [`crate::gaussian::gouy_phase_laguerre_gauss`].
///
/// # References
/// Method: `docs/methods/modes.md#laguerre_gauss_amplitude` (kind: published).
/// Source not complete yet: only a web page (licence CC BY-SA), not an accepted source of the
/// owner decision of 2026-12-25; needs a paper that was read.
/// - Wikipedia contributors (2026). Gaussian beam.
///   <https://en.wikipedia.org/wiki/Gaussian_beam> Locator: sections Hermite-Gaussian modes and
///   Laguerre-Gaussian modes; read through taskrow2026modes.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn laguerre_gauss_amplitude<T: Float>(
    p: u32,
    l: i32,
    r: T,
    phi: T,
    z: T,
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<(T, T), Error> {
    let (mag, phase) = lg_parts((p, l), (r, phi, z), (waist_radius, wavelength, index))?;
    to_pair(mag, phase)
}

/// Finds how bright a Laguerre-Gauss laser mode is at one point.
/// Use it to plot or integrate a ring profile when the phase does not matter.
///
/// # Usage
/// Same inputs as [`laguerre_gauss_amplitude`]. The result has the unit length^-2.
///
/// # Errors
/// As [`laguerre_gauss_amplitude`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::laguerre_gauss_intensity;
/// let i = laguerre_gauss_intensity(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
/// assert!((i - 2.0 / core::f64::consts::PI / 1e-6).abs() <= 1e-9 * i);
/// ```
///
/// # See also
/// [`laguerre_gauss_amplitude`].
///
/// # References
/// Method: `docs/methods/modes.md#laguerre_gauss_intensity` (kind: published).
/// Source not complete yet: only a web page (licence CC BY-SA), not an accepted source of the
/// owner decision of 2026-12-25; needs a paper that was read.
/// - Wikipedia contributors (2026). Gaussian beam.
///   <https://en.wikipedia.org/wiki/Gaussian_beam> Locator: sections Hermite-Gaussian modes and
///   Laguerre-Gaussian modes; read through taskrow2026modes.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn laguerre_gauss_intensity<T: Float>(
    p: u32,
    l: i32,
    r: T,
    phi: T,
    z: T,
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<T, Error> {
    let (mag, _) = lg_parts((p, l), (r, phi, z), (waist_radius, wavelength, index))?;
    let v = T::from_f64(mag * mag);
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

/// Finds the light field of a beam with a different waist and focus on each axis.
/// Use it for the output of a diode laser or a beam after a cylindrical lens.
///
/// Returns `(re, im)` of the product of two one-dimensional factors, for `q` in `x`, `y`:
/// `(2 / (pi w_q^2))^(1/4) exp(-q^2 / w_q^2) exp(-i k q^2 / (2 R_q)) exp(i atan(dz_q / zR_q) / 2)`,
/// where `dz_x = z - z0_x`, `dz_y = z - z0_y`, and `w_q`, `R_q`, `zR_q` follow from `waist_x`
/// or `waist_y`. The total power is 1.
///
/// # Usage
/// `waist_x`, `waist_y` are `1/e^2` intensity radii; `z0_x`, `z0_y` are the positions of the
/// foci on the `z` axis. All lengths share one unit. Each factor carries half of the Gouy
/// phase. Sign rule as in the module docs.
///
/// # Errors
/// [`Error::InvalidInput`] (named) for a nonfinite `x`, `y`, `z`, `z0_x` or `z0_y`, or a
/// nonfinite or nonpositive `waist_x`, `waist_y`, `wavelength` or `index`; [`Error::NoValue`]
/// for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::elliptical_gauss_amplitude;
/// let (re, im) =
///     elliptical_gauss_amplitude(0.0_f64, 0.0, 0.0, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0).unwrap();
/// assert!(re > 0.0 && im.abs() <= f64::EPSILON * re);
/// ```
///
/// # See also
/// [`hermite_gauss_amplitude`] with orders 0 for the round beam.
///
/// # References
/// Method: `docs/methods/modes.md#elliptical_gauss_amplitude` (kind: published).
/// Source not complete yet: only a web page (licence CC BY-SA), not an accepted source of the
/// owner decision of 2026-12-25; needs a paper that was read.
/// - Wikipedia contributors (2026). Gaussian beam.
///   <https://en.wikipedia.org/wiki/Gaussian_beam> Locator: sections Hermite-Gaussian modes and
///   Laguerre-Gaussian modes; read through taskrow2026modes.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
#[expect(
    clippy::too_many_arguments,
    reason = "stays: nine-argument public signature fixed by the task row, a change would break the public API"
)]
pub fn elliptical_gauss_amplitude<T: Float>(
    x: T,
    y: T,
    z: T,
    waist_x: T,
    waist_y: T,
    z0_x: T,
    z0_y: T,
    wavelength: T,
    index: T,
) -> Result<(T, T), Error> {
    check_finite("x", x)?;
    check_finite("y", y)?;
    check_finite("z", z)?;
    check_positive("waist_x", waist_x)?;
    check_positive("waist_y", waist_y)?;
    check_finite("z0_x", z0_x)?;
    check_finite("z0_y", z0_y)?;
    check_positive("wavelength", wavelength)?;
    check_positive("index", index)?;
    let (wl, n, z) = (wavelength.to_f64(), index.to_f64(), z.to_f64());
    let bx = beam(waist_x.to_f64(), wl, n, z - z0_x.to_f64())?;
    let by = beam(waist_y.to_f64(), wl, n, z - z0_y.to_f64())?;
    let (x, y) = (x.to_f64(), y.to_f64());
    let mag = libm::sqrt(2.0 / core::f64::consts::PI) / libm::sqrt(bx.w * by.w)
        * libm::exp(-(x / bx.w) * (x / bx.w) - (y / by.w) * (y / by.w));
    let phase = -0.5 * bx.k * x * x * bx.curv - 0.5 * by.k * y * y * by.curv
        + f64::midpoint(bx.psi, by.psi);
    to_pair(mag, phase)
}
