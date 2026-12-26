//! Numbers with an uncertainty for `beam::transform_q`, `beam::mode_overlap`,
//! `cavity::round_trip_q`, `cavity::round_trip_gouy` and `cavity::round_trip_stability`
//! (`_u` and `_propagate` forms). A complex beam parameter is 2 measured numbers (`re`, `im`); a
//! matrix is 4 (`a`, `b`, `c`, `d`). The value is the plain result, bit for bit. The derivatives are
//! exact. Rules:
//!
//! - An imaginary part has the range `im > 0`: the `near_limit` warning names it within 2 standard
//!   deviations of 0.
//! - `transform_q`: `C q + D = 0` is a pole; an output is unavailable within 2 standard deviations of
//!   it. The switch of Smith's division (`abs(dr) = abs(di)`) changes only rounding, not the slope.
//! - `mode_overlap`: the clamp at 1 acts only on rounding; the slope at the maximum is 0.
//! - `round_trip_*`: `b = 0` is an excluded edge where `abs(b)` and the sign of `b` jump; an output is
//!   unavailable within 2 standard deviations of it. The `near_limit` warning names the input `a`
//!   when `abs(t) + 2 sigma(t) >= 1` for the stability `t = (a + d) / 2`.
//!
//! These items are re-exported from `crate::beam` and `crate::cavity`.

use crate::beam::{mode_overlap, transform_q};
use crate::cavity::{round_trip_gouy, round_trip_q, round_trip_stability};
use crate::dual::Dual;
use crate::float::Float;
use crate::types::{Complex, RayMatrix};
use crate::uncertain::{
    Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError, Warning, WarningKind,
    propagate_std,
};
use crate::uncertain_many::{Spec, run_many, single, split_measured};

type Cores<T, const N: usize, const M: usize> = Result<PropagatedMany<T, N, M>, UncertainError>;

const MATRIX_NAMES: [&str; 4] = ["a", "b", "c", "d"];

fn transform_q_core<T: Float>(
    x: [T; 6],
    s: [T; 6],
    r: Option<&[[T; 6]; 6]>,
    full: bool,
) -> Cores<T, 6, 2> {
    let spec = Spec {
        names: ["m.a", "m.b", "m.c", "m.d", "q.re", "q.im"],
        positive: [false, false, false, false, false, true],
        edge: [0.0; 6],
        pole: Some(|v| {
            let (dr, di) = (v[2] * v[4] + v[3], v[2] * v[5]);
            let h = libm::hypot(dr, di);
            // gradient of hypot(dr, di) with respect to a, b, c, d, q.re, q.im
            let (gr, gi) = if h > 0.0 {
                (dr / h, di / h)
            } else {
                (0.0, 0.0)
            };
            (
                h,
                [0.0, 0.0, gr * v[4] + gi * v[5], gr, gr * v[2], gi * v[2]],
            )
        }),
    };
    run_many(
        &spec,
        |v, _| {
            let [a, b, c, d, qr, qi] = Dual::<6>::inputs(v);
            let nr = a.mul(qr).add(b);
            let ni = a.mul(qi);
            let dr = c.mul(qr).add(d);
            let di = c.mul(qi);
            let den = dr.mul(dr).add(di.mul(di));
            let re = nr.mul(dr).add(ni.mul(di)).div(den);
            let im = ni.mul(dr).sub(nr.mul(di)).div(den);
            [re.d, im.d]
        },
        transform_q(
            RayMatrix::new(x[0], x[1], x[2], x[3]),
            Complex::new(x[4], x[5]),
        )
        .map(|q| [q.re, q.im]),
        x,
        s,
        r,
        full,
    )
}

fn mode_overlap_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let spec = Spec {
        names: ["q1.re", "q1.im", "q2.re", "q2.im"],
        positive: [false, true, false, true],
        edge: [0.0; 4],
        pole: None,
    };
    single(run_many(
        &spec,
        |v, _| {
            let [r1, i1, r2, i2] = Dual::<4>::inputs(v);
            let four = Dual::<4>::constant(4.0);
            let dx = r1.sub(r2);
            let sum = i1.add(i2);
            let w = four.mul(i1).mul(i2).div(dx.mul(dx).add(sum.mul(sum)));
            [w.d]
        },
        mode_overlap(Complex::new(x[0], x[1]), Complex::new(x[2], x[3])).map(|w| [w]),
        x,
        s,
        r,
        full,
    )?)
}

/// The stability `t = (a + d) / 2` is within 2 standard deviations of the edge `abs(t) = 1`.
fn stability_edge(v: [f64; 4], u: [f64; 4], r: Option<&[[f64; 4]; 4]>) -> bool {
    let t = f64::midpoint(v[0], v[3]);
    let s = propagate_std(&[0.5, 0.0, 0.0, 0.5], &u, r);
    t.abs() + 2.0 * s >= 1.0 && s > 0.0
}

fn round_trip_spec() -> Spec<4, 1> {
    Spec {
        names: MATRIX_NAMES,
        positive: [false; 4],
        edge: [0.0; 4],
        pole: Some(|v| (v[1], [0.0, 1.0, 0.0, 0.0])),
    }
}

fn warn_edge<T: Float, const M: usize>(
    mut p: PropagatedMany<T, 4, M>,
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> PropagatedMany<T, 4, M> {
    let rf = r.map(|m| m.map(|row| row.map(Float::to_f64)));
    if stability_edge(x.map(Float::to_f64), s.map(Float::to_f64), rf.as_ref()) {
        for o in p.outputs.iter_mut().flatten() {
            if o.warning.is_none() {
                o.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: "a",
                });
            }
        }
    }
    p
}

fn round_trip_q_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Cores<T, 4, 2> {
    let spec = Spec::<4, 2> {
        names: MATRIX_NAMES,
        positive: [false; 4],
        edge: [0.0; 4],
        pole: round_trip_spec().pole,
    };
    let plain = round_trip_q(RayMatrix::new(x[0], x[1], x[2], x[3])).map(|q| [q.re, q.im]);
    let p = run_many(
        &spec,
        |v, _| {
            let [a, b, _, d] = Dual::<4>::inputs(v);
            let half = Dual::<4>::constant(0.5);
            let one = Dual::<4>::constant(1.0);
            let t = a.add(d).mul(half);
            let sq = one.sub(t.mul(t));
            let h = d.sub(a).mul(half);
            let den = h.mul(h).add(sq);
            let sign = if v[1] < 0.0 { -1.0 } else { 1.0 };
            let re = b.mul(h).div(den);
            let im = b.mul(Dual::<4>::constant(sign)).mul(sq.sqrt()).div(den);
            [re.d, im.d]
        },
        plain,
        x,
        s,
        r,
        full,
    )?;
    Ok(warn_edge(p, x, s, r))
}

fn round_trip_gouy_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let p = run_many(
        &round_trip_spec(),
        |v, _| {
            let t = f64::midpoint(v[0], v[3]);
            let sq = ((1.0 - t) * (1.0 + t)).sqrt();
            let k = if v[1] > 0.0 { -1.0 } else { 1.0 } * 0.5 / sq;
            [[k, 0.0, 0.0, k]]
        },
        round_trip_gouy(RayMatrix::new(x[0], x[1], x[2], x[3])).map(|g| [g]),
        x,
        s,
        r,
        full,
    )?;
    single(warn_edge(p, x, s, r))
}

fn round_trip_stability_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let p = run_many(
        &round_trip_spec(),
        |_, _| [[0.5, 0.0, 0.0, 0.5]],
        round_trip_stability(RayMatrix::new(x[0], x[1], x[2], x[3])).map(|t| [t]),
        x,
        s,
        r,
        full,
    )?;
    single(warn_edge(p, x, s, r))
}

fn q_pair<T: Float>(q: Complex<Measured<T>>) -> [Measured<T>; 2] {
    [q.re, q.im]
}

fn matrix_pair<T: Float>(m: RayMatrix<Measured<T>>) -> [Measured<T>; 4] {
    [m.a, m.b, m.c, m.d]
}

/// The result of [`transform_q`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs as [`transform_q`]; each of the 4 matrix elements and the 2 parts of `q` is one
/// [`Measured`]. The outputs are the real and the imaginary part of the new `q`. A `near_limit`
/// warning names `q.im` within 2 standard deviations of 0. An output is unavailable within 2
/// standard deviations of the pole `C q + D = 0`.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::transform_q_u;
/// use ricemath_paraxial::{Complex, RayMatrix};
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.0).unwrap();
/// let m = RayMatrix::new(e(1.0), e(1.0), e(0.0), e(1.0));
/// let r = transform_q_u(m, Complex::new(e(0.0), e(1.0))).unwrap();
/// assert_eq!(r[0].unwrap().value, 1.0);
/// ```
///
/// # See also
/// [`transform_q`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `transform_q`.
/// Source not complete yet: same as `transform_q`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn transform_q_u<T: Float>(
    m: RayMatrix<Measured<T>>,
    q: Complex<Measured<T>>,
) -> Result<[Field<T>; 2], UncertainError> {
    let [a, b, c, d] = matrix_pair(m);
    let [re, im] = q_pair(q);
    let (x, s) = split_measured([a, b, c, d, re, im]);
    transform_q_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`transform_q`] with the full gradient. Inputs: `a`, `b`, `c`, `d`, `q.re`, `q.im`. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`transform_q_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::transform_q_propagate;
/// let p = transform_q_propagate([1.0_f64, 1.0, 0.0, 1.0, 0.0, 1.0], [0.0; 6], None).unwrap();
/// assert_eq!(p.gradient[0][1], 1.0);
/// ```
///
/// # See also
/// [`transform_q`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `transform_q`.
/// Source not complete yet: same as `transform_q`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn transform_q_propagate<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PropagatedMany<T, 6, 2>, UncertainError> {
    transform_q_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`mode_overlap`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs as [`mode_overlap`]; each of the 4 parts (`q1.re`, `q1.im`, `q2.re`, `q2.im`) is one
/// [`Measured`]. A `near_limit` warning names an imaginary part within 2 standard deviations of 0.
/// The clamp at 1 only guards rounding; the slope at the maximum is 0.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::mode_overlap_u;
/// use ricemath_paraxial::Complex;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.01).unwrap();
/// let r = mode_overlap_u(Complex::new(e(0.0), e(1.0)), Complex::new(e(0.5), e(1.0))).unwrap();
/// assert!(r.value < 1.0);
/// ```
///
/// # See also
/// [`mode_overlap`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `mode_overlap`.
/// Source not complete yet: same as `mode_overlap`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn mode_overlap_u<T: Float>(
    q1: Complex<Measured<T>>,
    q2: Complex<Measured<T>>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([q1.re, q1.im, q2.re, q2.im]);
    mode_overlap_core(x, s, None, false).map(|p| p.output)
}

/// The result of [`mode_overlap`] with the full gradient. Inputs: `q1.re`, `q1.im`, `q2.re`, `q2.im`. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`mode_overlap_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::beam::mode_overlap_propagate;
/// let p = mode_overlap_propagate([0.0_f64, 1.0, 0.5, 2.0], [0.0; 4], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # See also
/// [`mode_overlap`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `mode_overlap`.
/// Source not complete yet: same as `mode_overlap`, which is in this list.
///
/// # Further reading
///
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn mode_overlap_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    mode_overlap_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`round_trip_q`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same input as [`round_trip_q`]; each of the 4 elements is one [`Measured`]. The outputs are the
/// real and imaginary part of `q`. An output is unavailable within 2 standard deviations of `b = 0`
/// (`abs(b)` has a corner there). A `near_limit` warning names `a` when the stability is within 2
/// standard deviations of the edge `abs(t) = 1`.
///
/// # Usage
/// Use the plain call when no element has an uncertainty.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::round_trip_q_u;
/// use ricemath_paraxial::RayMatrix;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.0).unwrap();
/// let r = round_trip_q_u(RayMatrix::new(e(0.5), e(1.0), e(-0.5), e(0.5))).unwrap();
/// assert!(r[1].unwrap().value > 0.0);
/// ```
///
/// # See also
/// [`round_trip_q`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `round_trip_q`.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_q_u<T: Float>(
    m: RayMatrix<Measured<T>>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured(matrix_pair(m));
    round_trip_q_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`round_trip_q`] with the full gradient. Inputs: `a`, `b`, `c`, `d`. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`round_trip_q_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::round_trip_q_propagate;
/// let p = round_trip_q_propagate([0.5_f64, 1.0, -0.5, 0.5], [0.0; 4], None).unwrap();
/// assert_eq!(p.gradient[0][2], 0.0);
/// ```
///
/// # See also
/// [`round_trip_q`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `round_trip_q`.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_q_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError> {
    round_trip_q_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`round_trip_gouy`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same input as [`round_trip_gouy`]; each of the 4 elements is one [`Measured`]. The phase jumps
/// at `b = 0`: the output is unavailable within 2 standard deviations of it. A `near_limit` warning
/// names `a` when the stability is within 2 standard deviations of `abs(t) = 1`.
///
/// # Usage
/// Use the plain call when no element has an uncertainty.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::round_trip_gouy_u;
/// use ricemath_paraxial::RayMatrix;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.0).unwrap();
/// let r = round_trip_gouy_u(RayMatrix::new(e(0.5), e(1.0), e(-0.5), e(0.5))).unwrap();
/// assert!(r.value > 0.0);
/// ```
///
/// # See also
/// [`round_trip_gouy`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `round_trip_gouy`.
/// Source not complete yet: same as `round_trip_gouy`, which is in this list.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_gouy_u<T: Float>(
    m: RayMatrix<Measured<T>>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured(matrix_pair(m));
    round_trip_gouy_core(x, s, None, false).map(|p| p.output)
}

/// The result of [`round_trip_gouy`] with the full gradient. Inputs: `a`, `b`, `c`, `d`. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`round_trip_gouy_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::round_trip_gouy_propagate;
/// let p = round_trip_gouy_propagate([0.5_f64, 1.0, -0.5, 0.5], [0.0; 4], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # See also
/// [`round_trip_gouy`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `round_trip_gouy`.
/// Source not complete yet: same as `round_trip_gouy`, which is in this list.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_gouy_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    round_trip_gouy_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`round_trip_stability`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same input as [`round_trip_stability`]; each of the 4 elements is one [`Measured`]. The output is
/// `t = (a + d) / 2`. The output is unavailable within 2 standard deviations of `b = 0` (an excluded
/// edge). A `near_limit` warning names `a` when `abs(t)` is within 2 standard deviations of 1.
///
/// # Usage
/// Use the plain call when no element has an uncertainty.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::round_trip_stability_u;
/// use ricemath_paraxial::RayMatrix;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.0).unwrap();
/// let r = round_trip_stability_u(RayMatrix::new(e(0.5), e(1.0), e(-0.5), e(0.5))).unwrap();
/// assert_eq!(r.value, 0.5);
/// ```
///
/// # See also
/// [`round_trip_stability`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `round_trip_stability`.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_stability_u<T: Float>(
    m: RayMatrix<Measured<T>>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured(matrix_pair(m));
    round_trip_stability_core(x, s, None, false).map(|p| p.output)
}

/// The result of [`round_trip_stability`] with the full gradient (`[1/2, 0, 0, 1/2]`). Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`round_trip_stability_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::round_trip_stability_propagate;
/// let p = round_trip_stability_propagate([0.5_f64, 1.0, -0.5, 0.5], [0.0; 4], None).unwrap();
/// assert_eq!(p.gradient, [0.5, 0.0, 0.0, 0.5]);
/// ```
///
/// # See also
/// [`round_trip_stability`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `round_trip_stability`.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn round_trip_stability_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    round_trip_stability_core(values, std_devs, correlation.as_ref(), true)
}
