//! Numbers with an uncertainty for the functions of `gaussian` (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact; the value is the result of the
//! plain function, bit for bit. These items are re-exported from `crate::gaussian`.

use crate::error::Error;
use crate::float::Float;
use crate::gaussian::{beam_radius, gouy_phase, rayleigh_range, wavefront_curvature};
use crate::uncertain::{
    Call, Measured, Propagated, Uncertain, UncertainError, check_correlation, check_std, finish,
};

/// Run one function with one output for the `_u` and `_propagate` forms.
fn run<T: Float, const N: usize>(
    plain: Result<T, Error>,
    x: [T; N],
    std_devs: [T; N],
    names: [&'static str; N],
    positive: [bool; N],
    gradient: impl FnOnce([f64; N], f64) -> [f64; N],
    correlation: Option<&[[T; N]; N]>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let u = check_std(std_devs, names)?;
    let r = match correlation {
        Some(m) => Some(check_correlation(m)?),
        None => None,
    };
    let value = plain?;
    let v = x.map(Float::to_f64);
    let grad = gradient(v, value.to_f64());
    finish(
        &Call {
            value,
            grad,
            v,
            u,
            positive,
            names,
        },
        r.as_ref(),
        full,
    )
}

fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (m.map(|input| input.value()), m.map(|input| input.std_dev()))
}

fn rayleigh_range_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(
        rayleigh_range(x[0], x[1], x[2]),
        x,
        s,
        ["waist_radius", "wavelength", "index"],
        [true; 3],
        |v, zr| [2.0 * zr / v[0], -zr / v[1], zr / v[2]],
        r,
        full,
    )
}

/// The Rayleigh range of a beam with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`rayleigh_range`]; each is a [`Measured`]. The value is the
/// plain result. The standard deviation is a length. A `near_limit` warning names an input whose
/// value minus 2 standard deviations is not positive.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::rayleigh_range_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let w = Measured::new(0.001_f64, 1e-5).unwrap();
/// let r = rayleigh_range_u(w, Measured::exact(1e-6), Measured::exact(1.0)).unwrap();
/// assert!((r.std_dev / r.value - 0.02).abs() < 1e-12);
/// ```
///
/// # See also
/// [`rayleigh_range`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `rayleigh_range`.
///
/// # Further reading
///
/// [Rayleigh length](https://en.wikipedia.org/wiki/Rayleigh_length) on English Wikipedia.
pub fn rayleigh_range_u<T: Float>(
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split([waist_radius, wavelength, index]);
    rayleigh_range_core(x, s, None, false).map(|p| p.output)
}

/// The Rayleigh range with the full gradient: `values`, `std_devs` and an optional correlation
/// matrix, in the order of [`rayleigh_range`]. The gradient holds every partial derivative.
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`rayleigh_range_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not
/// symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::rayleigh_range_propagate;
/// let p = rayleigh_range_propagate([0.001_f64, 1e-6, 1.0], [1e-5, 0.0, 0.0], None).unwrap();
/// assert!((p.gradient[0] - 2.0 * p.output.value / 0.001).abs() < 1e-6);
/// ```
///
/// # See also
/// [`rayleigh_range`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `rayleigh_range`.
///
/// # Further reading
///
/// [Rayleigh length](https://en.wikipedia.org/wiki/Rayleigh_length) on English Wikipedia.
pub fn rayleigh_range_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    rayleigh_range_core(values, std_devs, correlation.as_ref(), true)
}

fn beam_radius_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(
        beam_radius(x[0], x[1], x[2]),
        x,
        s,
        ["waist_radius", "rayleigh_range", "z"],
        [true, true, false],
        |v, w| {
            let t = v[2] / v[1];
            let q = Float::sqrt(1.0 + t * t);
            [w / v[0], -v[0] * t * t / (v[1] * q), v[0] * t / (v[1] * q)]
        },
        r,
        full,
    )
}

/// The beam radius at `z` with measured inputs, in the order of [`beam_radius`]. The standard
/// deviation is a length. A `near_limit` warning names `waist_radius` or `rayleigh_range` when it
/// is within 2 standard deviations of 0. `z` has no limit.
/// Use it when the inputs are measured with an uncertainty.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::beam_radius_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let z = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = beam_radius_u(Measured::exact(1e-3), Measured::exact(3.0), z).unwrap();
/// assert!(r.std_dev > 0.0 && r.warning.is_none());
/// ```
///
/// # See also
/// [`beam_radius`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `beam_radius`.
/// Source not complete yet: same as `beam_radius`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn beam_radius_u<T: Float>(
    waist_radius: Measured<T>,
    rayleigh_range: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split([waist_radius, rayleigh_range, z]);
    beam_radius_core(x, s, None, false).map(|p| p.output)
}

/// The beam radius with the full gradient, in the order of [`beam_radius`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`rayleigh_range_propagate`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::beam_radius_propagate;
/// let p = beam_radius_propagate([1e-3_f64, 3.0, 0.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.gradient[2], 0.0);
/// ```
///
/// # See also
/// [`beam_radius`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `beam_radius`.
/// Source not complete yet: same as `beam_radius`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn beam_radius_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    beam_radius_core(values, std_devs, correlation.as_ref(), true)
}

fn wavefront_curvature_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    run(
        wavefront_curvature(x[0], x[1]),
        x,
        s,
        ["rayleigh_range", "z"],
        [true, false],
        |v, _| {
            let (zr, z) = (v[0], v[1]);
            let h2 = z * z + zr * zr;
            [-2.0 * z * zr / (h2 * h2), (zr * zr - z * z) / (h2 * h2)]
        },
        r,
        full,
    )
}

/// The curvature of the wavefront at `z` with measured inputs, in the order of
/// [`wavefront_curvature`]. The standard deviation is in 1/length.
/// Use it when the inputs are measured with an uncertainty.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::wavefront_curvature_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let z = Measured::new(1.0_f64, 0.1).unwrap();
/// let c = wavefront_curvature_u(Measured::exact(2.0), z).unwrap();
/// assert!(c.std_dev > 0.0);
/// ```
///
/// # See also
/// [`wavefront_curvature`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `wavefront_curvature`.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn wavefront_curvature_u<T: Float>(
    rayleigh_range: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split([rayleigh_range, z]);
    wavefront_curvature_core(x, s, None, false).map(|p| p.output)
}

/// The wavefront curvature with the full gradient, in the order of [`wavefront_curvature`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`rayleigh_range_propagate`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::wavefront_curvature_propagate;
/// let p = wavefront_curvature_propagate([2.0_f64, 0.0], [0.0; 2], None).unwrap();
/// assert_eq!(p.gradient[1], 0.25);
/// ```
///
/// # See also
/// [`wavefront_curvature`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `wavefront_curvature`.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn wavefront_curvature_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    wavefront_curvature_core(values, std_devs, correlation.as_ref(), true)
}

fn gouy_phase_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    run(
        gouy_phase(x[0], x[1]),
        x,
        s,
        ["rayleigh_range", "z"],
        [true, false],
        |v, _| {
            let h2 = v[1] * v[1] + v[0] * v[0];
            [-v[1] / h2, v[0] / h2]
        },
        r,
        full,
    )
}

/// The Gouy phase at `z` with measured inputs, in the order of [`gouy_phase`]. The standard
/// deviation is in radians.
/// Use it when the inputs are measured with an uncertainty.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::gouy_phase_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let z = Measured::new(1.0_f64, 0.1).unwrap();
/// let g = gouy_phase_u(Measured::exact(1.0), z).unwrap();
/// assert!((g.std_dev - 0.05).abs() < 1e-15);
/// ```
///
/// # See also
/// [`gouy_phase`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase`.
/// Source not complete yet: same as `gouy_phase`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_u<T: Float>(
    rayleigh_range: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split([rayleigh_range, z]);
    gouy_phase_core(x, s, None, false).map(|p| p.output)
}

/// The Gouy phase with the full gradient, in the order of [`gouy_phase`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`rayleigh_range_propagate`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::gouy_phase_propagate;
/// let p = gouy_phase_propagate([1.0_f64, 1.0], [0.0; 2], None).unwrap();
/// assert_eq!(p.gradient, [-0.5, 0.5]);
/// ```
///
/// # See also
/// [`gouy_phase`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase`.
/// Source not complete yet: same as `gouy_phase`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    gouy_phase_core(values, std_devs, correlation.as_ref(), true)
}
