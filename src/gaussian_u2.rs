//! Numbers with an uncertainty for the functions of `gaussian`, part 2 (`_u` and `_propagate`).
//!
//! The plain functions do not change. The derivatives are exact; the value is the result of the
//! plain function, bit for bit. These items are re-exported from `crate::gaussian`. The orders
//! `m`, `n`, `p`, `l` are integers and stay plain arguments, after the real inputs.

use crate::error::Error;
use crate::float::Float;
use crate::gaussian::{
    divergence_half_angle, divergence_half_angle_m2, gouy_phase_hermite_gauss,
    gouy_phase_laguerre_gauss, rayleigh_range_m2, waist_from_beam,
};
use crate::uncertain::{Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError};
use crate::uncertain_many::{Spec, run_many, single, split_measured};

fn one<T: Float>(r: Result<T, Error>) -> Result<[T; 1], Error> {
    r.map(|v| [v])
}

fn beam_spec() -> Spec<3, 1> {
    Spec {
        names: ["waist_radius", "wavelength", "index"],
        positive: [true; 3],
        edge: [0.0; 3],
        pole: None,
    }
}

fn m2_spec() -> Spec<4, 1> {
    Spec {
        names: ["waist_radius", "wavelength", "index", "m2"],
        positive: [true; 4],
        edge: [0.0, 0.0, 0.0, 1.0],
        pole: None,
    }
}

fn gouy_spec() -> Spec<2, 1> {
    Spec {
        names: ["rayleigh_range", "z"],
        positive: [true, false],
        edge: [0.0; 2],
        pole: None,
    }
}

fn divergence_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<PropagatedMany<T, 3, 1>, UncertainError> {
    run_many(
        &beam_spec(),
        |v, o| [[-o[0] / v[0], o[0] / v[1], -o[0] / v[2]]],
        one(divergence_half_angle(x[0], x[1], x[2])),
        x,
        s,
        r,
        full,
    )
}

/// The half angle at which a laser beam spreads, with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`divergence_half_angle`]. The value is the plain result,
/// bit for bit. The standard deviation is an angle in radian. A `near_limit` warning names an
/// input whose value minus 2 standard deviations is not positive.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::divergence_half_angle_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let w = Measured::new(0.001_f64, 1e-5).unwrap();
/// let r = divergence_half_angle_u(w, Measured::exact(1e-6), Measured::exact(1.0)).unwrap();
/// assert!((r.std_dev / r.value - 0.01).abs() < 1e-12);
/// ```
///
/// # See also
/// [`divergence_half_angle`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `divergence_half_angle`.
///
/// # Further reading
///
/// [Beam divergence](https://en.wikipedia.org/wiki/Beam_divergence) on English Wikipedia.
pub fn divergence_half_angle_u<T: Float>(
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([waist_radius, wavelength, index]);
    divergence_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The half angle of a beam with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`divergence_half_angle`]. The gradient holds every
/// partial derivative, also of an exact input. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`divergence_half_angle_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not
/// symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::divergence_half_angle_propagate;
/// let p = divergence_half_angle_propagate([0.001_f64, 1e-6, 1.0], [1e-5, 0.0, 0.0], None).unwrap();
/// assert!((p.gradient[0] + p.output.value / 0.001).abs() < 1e-9);
/// ```
///
/// # See also
/// [`divergence_half_angle`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `divergence_half_angle`.
///
/// # Further reading
///
/// [Beam divergence](https://en.wikipedia.org/wiki/Beam_divergence) on English Wikipedia.
pub fn divergence_half_angle_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    divergence_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

fn waist_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError> {
    let spec = Spec {
        names: ["beam_radius", "curvature", "wavelength", "index"],
        positive: [true, false, true, true],
        edge: [0.0; 4],
        pole: None,
    };
    run_many(
        &spec,
        |v, o| {
            let [w, c, l, n] = v;
            let k = l / (core::f64::consts::PI * n);
            let b = k / (w * w);
            let h = libm::hypot(c, b);
            let h2 = h * h;
            let h4 = h2 * h2;
            let zr = b / h2;
            let (db0, db2, db3) = (-2.0 * b / w, b / l, -b / n);
            let a = (c * c - b * b) / h4;
            let g = -2.0 * b * c / h4;
            let two_r = 2.0 * o[0];
            let (dk2, dk3) = (k / l, -k / n);
            let radius = [
                k * (a * db0) / two_r,
                k * g / two_r,
                (dk2 * zr + k * (a * db2)) / two_r,
                (dk3 * zr + k * (a * db3)) / two_r,
            ];
            let dzq = [g * db0, -a, g * db2, g * db3];
            [radius, dzq.map(|d| -d)]
        },
        waist_from_beam(x[0], x[1], x[2], x[3]).map(|w| [w.radius, w.position]),
        x,
        s,
        r,
        full,
    )
}

/// The narrowest radius and its place for a measured beam, with measured inputs.
/// Use it when the beam is measured at one plane with an uncertainty.
///
/// Same inputs, in the same order, as [`waist_from_beam`]. The result is `[radius, position]`;
/// each is a [`Field`] with the bits of the plain value. Radius and position are lengths.
/// A `near_limit` warning names `beam_radius`, `wavelength` or `index` when it is within 2
/// standard deviations of 0. `curvature` has no limit; `curvature` 0 is smooth.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::waist_from_beam_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let w = Measured::new(0.001_f64, 1e-5).unwrap();
/// let [radius, position] =
///     waist_from_beam_u(w, Measured::exact(0.0), Measured::exact(1e-6), Measured::exact(1.0))
///         .unwrap();
/// assert!(radius.unwrap().std_dev > 0.0 && position.unwrap().std_dev == 0.0);
/// ```
///
/// # See also
/// [`waist_from_beam`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `waist_from_beam`.
///
/// # Further reading
///
/// [Complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) on English Wikipedia.
pub fn waist_from_beam_u<T: Float>(
    beam_radius: Measured<T>,
    curvature: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured([beam_radius, curvature, wavelength, index]);
    waist_core(x, s, None, false).map(|p| p.outputs)
}

/// The waist of a measured beam with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`waist_from_beam`]. `gradient[0]` is of the radius,
/// `gradient[1]` of the position. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`waist_from_beam_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not
/// symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::waist_from_beam_propagate;
/// let p = waist_from_beam_propagate([0.001_f64, 0.0, 1e-6, 1.0], [1e-5, 0.0, 0.0, 0.0], None)
///     .unwrap();
/// assert!((p.gradient[0][0] - 1.0).abs() < 1e-9);
/// ```
///
/// # See also
/// [`waist_from_beam`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `waist_from_beam`.
///
/// # Further reading
///
/// [Complex beam parameter](https://en.wikipedia.org/wiki/Complex_beam_parameter) on English Wikipedia.
pub fn waist_from_beam_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError> {
    waist_core(values, std_devs, correlation.as_ref(), true)
}

fn rayleigh_m2_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<PropagatedMany<T, 4, 1>, UncertainError> {
    run_many(
        &m2_spec(),
        |v, o| [[2.0 * o[0] / v[0], -o[0] / v[1], o[0] / v[2], -o[0] / v[3]]],
        one(rayleigh_range_m2(x[0], x[1], x[2], x[3])),
        x,
        s,
        r,
        full,
    )
}

/// The Rayleigh range of a real beam with measured inputs.
/// Use it when the inputs, with the beam quality factor `m2`, are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`rayleigh_range_m2`]. The value is the plain result. The
/// standard deviation is a length. A `near_limit` warning names an input whose value minus 2
/// standard deviations leaves its range (above 0, and `m2` at least 1).
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::rayleigh_range_m2_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let m2 = Measured::new(1.5_f64, 0.05).unwrap();
/// let r = rayleigh_range_m2_u(
///     Measured::exact(1e-3),
///     Measured::exact(1e-6),
///     Measured::exact(1.0),
///     m2,
/// )
/// .unwrap();
/// assert!((r.std_dev / r.value - 0.05 / 1.5).abs() < 1e-12);
/// ```
///
/// # See also
/// [`rayleigh_range_m2`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `rayleigh_range_m2`.
/// Source not complete yet: same as `rayleigh_range_m2`, which is in this list.
///
/// # Further reading
///
/// [Beam parameter product](https://en.wikipedia.org/wiki/Beam_parameter_product) on English Wikipedia.
pub fn rayleigh_range_m2_u<T: Float>(
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
    m2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([waist_radius, wavelength, index, m2]);
    rayleigh_m2_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The Rayleigh range of a real beam with the full gradient: `values`, `std_devs` and an
/// optional correlation matrix, in the order of [`rayleigh_range_m2`]. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`rayleigh_range_m2_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not
/// symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::rayleigh_range_m2_propagate;
/// let p = rayleigh_range_m2_propagate([1e-3_f64, 1e-6, 1.0, 2.0], [0.0; 4], None).unwrap();
/// assert!((p.gradient[3] + p.output.value / 2.0).abs() < 1e-6);
/// ```
///
/// # See also
/// [`rayleigh_range_m2`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `rayleigh_range_m2`.
/// Source not complete yet: same as `rayleigh_range_m2`, which is in this list.
///
/// # Further reading
///
/// [Beam parameter product](https://en.wikipedia.org/wiki/Beam_parameter_product) on English Wikipedia.
pub fn rayleigh_range_m2_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    rayleigh_m2_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

fn divergence_m2_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<PropagatedMany<T, 4, 1>, UncertainError> {
    run_many(
        &m2_spec(),
        |v, o| [[-o[0] / v[0], o[0] / v[1], -o[0] / v[2], o[0] / v[3]]],
        one(divergence_half_angle_m2(x[0], x[1], x[2], x[3])),
        x,
        s,
        r,
        full,
    )
}

/// The half angle of a real beam with measured inputs.
/// Use it when the inputs, with the beam quality factor `m2`, are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`divergence_half_angle_m2`]. The value is the plain
/// result. The standard deviation is an angle in radian. A `near_limit` warning names an input
/// whose value minus 2 standard deviations leaves its range (above 0, and `m2` at least 1).
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::divergence_half_angle_m2_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let m2 = Measured::new(1.5_f64, 0.05).unwrap();
/// let r = divergence_half_angle_m2_u(
///     Measured::exact(1e-3),
///     Measured::exact(1e-6),
///     Measured::exact(1.0),
///     m2,
/// )
/// .unwrap();
/// assert!((r.std_dev / r.value - 0.05 / 1.5).abs() < 1e-12);
/// ```
///
/// # See also
/// [`divergence_half_angle_m2`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `divergence_half_angle_m2`.
/// Source not complete yet: same as `divergence_half_angle_m2`, which is in this list.
///
/// # Further reading
///
/// [Beam divergence](https://en.wikipedia.org/wiki/Beam_divergence) on English Wikipedia.
pub fn divergence_half_angle_m2_u<T: Float>(
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
    m2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([waist_radius, wavelength, index, m2]);
    divergence_m2_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The half angle of a real beam with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`divergence_half_angle_m2`]. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`divergence_half_angle_m2_u`]; [`UncertainError::BadCorrelation`] for a matrix that is
/// not symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::divergence_half_angle_m2_propagate;
/// let p = divergence_half_angle_m2_propagate([1e-3_f64, 1e-6, 1.0, 2.0], [0.0; 4], None).unwrap();
/// assert!((p.gradient[3] - p.output.value / 2.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`divergence_half_angle_m2`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `divergence_half_angle_m2`.
/// Source not complete yet: same as `divergence_half_angle_m2`, which is in this list.
///
/// # Further reading
///
/// [Beam divergence](https://en.wikipedia.org/wiki/Beam_divergence) on English Wikipedia.
pub fn divergence_half_angle_m2_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    divergence_m2_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}

/// The slope of the Gouy phase times `k`: the gradient of `k * atan(z / zr)`.
fn gouy_gradient(v: [f64; 2], k: f64) -> [[f64; 2]; 1] {
    let h = libm::hypot(v[0], v[1]);
    [[-k * (v[1] / h) / h, k * (v[0] / h) / h]]
}

fn hermite_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
    m: u32,
    n: u32,
) -> Result<PropagatedMany<T, 2, 1>, UncertainError> {
    let k = f64::from(m) + f64::from(n) + 1.0;
    run_many(
        &gouy_spec(),
        |v, _| gouy_gradient(v, k),
        one(gouy_phase_hermite_gauss(x[0], x[1], m, n)),
        x,
        s,
        r,
        full,
    )
}

/// The Gouy phase of a Hermite-Gauss mode with measured inputs.
/// Use it when the Rayleigh range and the place are measured with an uncertainty.
///
/// Same real inputs, in the same order, as [`gouy_phase_hermite_gauss`]; the orders `m` and `n`
/// stay plain. The value is the plain result. The standard deviation is a phase in radian.
/// A `near_limit` warning names `rayleigh_range` when it is within 2 standard deviations of 0.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let z = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = gouy_phase_hermite_gauss_u(Measured::exact(1.0), z, 1, 2).unwrap();
/// assert!((r.std_dev - 4.0 * 0.01 / 2.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`gouy_phase_hermite_gauss`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase_hermite_gauss`.
/// Source not complete yet: same as `gouy_phase_hermite_gauss`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_hermite_gauss_u<T: Float>(
    rayleigh_range: Measured<T>,
    z: Measured<T>,
    m: u32,
    n: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([rayleigh_range, z]);
    hermite_core(x, s, None, false, m, n)
        .and_then(single)
        .map(|p| p.output)
}

/// The Gouy phase of a Hermite-Gauss mode with the full gradient: `values`, `std_devs` and an
/// optional correlation matrix, in the order of [`gouy_phase_hermite_gauss`], then `m` and `n`. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`gouy_phase_hermite_gauss_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not
/// symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss_propagate;
/// let p = gouy_phase_hermite_gauss_propagate([1.0_f64, 1.0], [0.0; 2], None, 0, 0).unwrap();
/// assert!((p.gradient[1] - 0.5).abs() < 1e-12);
/// ```
///
/// # See also
/// [`gouy_phase_hermite_gauss`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase_hermite_gauss`.
/// Source not complete yet: same as `gouy_phase_hermite_gauss`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_hermite_gauss_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    m: u32,
    n: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    hermite_core(values, std_devs, correlation.as_ref(), true, m, n).and_then(single)
}

fn laguerre_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
    p: u32,
    l: i32,
) -> Result<PropagatedMany<T, 2, 1>, UncertainError> {
    let k = 2.0 * f64::from(p) + f64::from(l.unsigned_abs()) + 1.0;
    run_many(
        &gouy_spec(),
        |v, _| gouy_gradient(v, k),
        one(gouy_phase_laguerre_gauss(x[0], x[1], p, l)),
        x,
        s,
        r,
        full,
    )
}

/// The Gouy phase of a Laguerre-Gauss mode with measured inputs.
/// Use it when the Rayleigh range and the place are measured with an uncertainty.
///
/// Same real inputs, in the same order, as [`gouy_phase_laguerre_gauss`]; the orders `p` and `l`
/// stay plain. The value is the plain result. The standard deviation is a phase in radian.
/// A `near_limit` warning names `rayleigh_range` when it is within 2 standard deviations of 0.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let z = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = gouy_phase_laguerre_gauss_u(Measured::exact(1.0), z, 1, -2).unwrap();
/// assert!((r.std_dev - 5.0 * 0.01 / 2.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`gouy_phase_laguerre_gauss`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase_laguerre_gauss`.
/// Source not complete yet: same as `gouy_phase_laguerre_gauss`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_laguerre_gauss_u<T: Float>(
    rayleigh_range: Measured<T>,
    z: Measured<T>,
    p: u32,
    l: i32,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([rayleigh_range, z]);
    laguerre_core(x, s, None, false, p, l)
        .and_then(single)
        .map(|o| o.output)
}

/// The Gouy phase of a Laguerre-Gauss mode with the full gradient: `values`, `std_devs` and an
/// optional correlation matrix, in the order of [`gouy_phase_laguerre_gauss`], then `p` and `l`. Use it when inputs are measured.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`gouy_phase_laguerre_gauss_u`]; [`UncertainError::BadCorrelation`] for a matrix that is
/// not symmetric, has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss_propagate;
/// let p = gouy_phase_laguerre_gauss_propagate([1.0_f64, 1.0], [0.0; 2], None, 0, 0).unwrap();
/// assert!((p.gradient[1] - 0.5).abs() < 1e-12);
/// ```
///
/// # See also
/// [`gouy_phase_laguerre_gauss`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `gouy_phase_laguerre_gauss`.
/// Source not complete yet: same as `gouy_phase_laguerre_gauss`, which is in this list.
///
/// # Further reading
///
/// [Gouy phase](https://en.wikipedia.org/wiki/Gouy_phase) on English Wikipedia.
pub fn gouy_phase_laguerre_gauss_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    p: u32,
    l: i32,
) -> Result<Propagated<T, 2>, UncertainError> {
    laguerre_core(values, std_devs, correlation.as_ref(), true, p, l).and_then(single)
}
