//! Numbers with an uncertainty for `compose`, `determinant`, `trace_ray` and `matrix_power`
//! (`_u` and `_propagate` forms). A matrix is 4 measured numbers in the order `a`, `b`, `c`, `d`; a
//! ray is its height and its slope. The integer `n` of `matrix_power` is exact. None of the four has
//! a seam, a range edge or a pole. The value is the plain result, bit for bit.
//! These items are re-exported from `crate::matrix`.

use crate::dual::Dual;
use crate::error::Error;
use crate::float::Float;
use crate::matrix::{compose, determinant, matrix_power, trace_ray};
use crate::types::{Ray, RayMatrix};
use crate::uncertain::{Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError};
use crate::uncertain_many::{Spec, run_many, single, split_measured};

type Cores<T, const N: usize, const M: usize> = Result<PropagatedMany<T, N, M>, UncertainError>;

fn elements<T: Float>(m: Result<RayMatrix<T>, Error>) -> Result<[T; 4], Error> {
    m.map(|m| [m.a, m.b, m.c, m.d])
}

fn matrix_of<T: Float>(x: &[T], at: usize) -> RayMatrix<T> {
    match x.get(at..at + 4) {
        Some([a, b, c, d]) => RayMatrix::new(*a, *b, *c, *d),
        _ => RayMatrix::identity(),
    }
}

const MATRIX_NAMES: [&str; 4] = ["a", "b", "c", "d"];

fn compose_core<T: Float>(
    x: [T; 8],
    s: [T; 8],
    r: Option<&[[T; 8]; 8]>,
    full: bool,
) -> Cores<T, 8, 4> {
    let spec = Spec {
        names: [
            "second.a", "second.b", "second.c", "second.d", "first.a", "first.b", "first.c",
            "first.d",
        ],
        positive: [false; 8],
        edge: [0.0; 8],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [sa, sb, sc, sd, fa, fb, fc, fd] = v;
            [
                [fa, fc, 0.0, 0.0, sa, 0.0, sb, 0.0],
                [fb, fd, 0.0, 0.0, 0.0, sa, 0.0, sb],
                [0.0, 0.0, fa, fc, sc, 0.0, sd, 0.0],
                [0.0, 0.0, fb, fd, 0.0, sc, 0.0, sd],
            ]
        },
        elements(compose(matrix_of(&x, 0), matrix_of(&x, 4))),
        x,
        s,
        r,
        full,
    )
}

fn determinant_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let spec = Spec {
        names: MATRIX_NAMES,
        positive: [false; 4],
        edge: [0.0; 4],
        pole: None,
    };
    single(run_many(
        &spec,
        |v, _| [[v[3], -v[2], -v[1], v[0]]],
        determinant(matrix_of(&x, 0)).map(|d| [d]),
        x,
        s,
        r,
        full,
    )?)
}

fn trace_ray_core<T: Float>(
    x: [T; 6],
    s: [T; 6],
    r: Option<&[[T; 6]; 6]>,
    full: bool,
) -> Cores<T, 6, 2> {
    let spec = Spec {
        names: ["m.a", "m.b", "m.c", "m.d", "ray.height", "ray.slope"],
        positive: [false; 6],
        edge: [0.0; 6],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [a, b, c, d, y, u] = v;
            [[y, u, 0.0, 0.0, a, b], [0.0, 0.0, y, u, c, d]]
        },
        trace_ray(matrix_of(&x, 0), Ray::new(x[4], x[5])).map(|r| [r.height, r.slope]),
        x,
        s,
        r,
        full,
    )
}

type DualMatrix = [Dual<4>; 4];

fn dual_product(s: &DualMatrix, f: &DualMatrix) -> DualMatrix {
    [
        s[0].mul(f[0]).add(s[1].mul(f[2])),
        s[0].mul(f[1]).add(s[1].mul(f[3])),
        s[2].mul(f[0]).add(s[3].mul(f[2])),
        s[2].mul(f[1]).add(s[3].mul(f[3])),
    ]
}

/// The derivatives of the 4 elements of `m^n` with respect to the 4 elements of `m`, by the same
/// squaring steps as `matrix_power`.
fn power_dual(v: [f64; 4], n: u32) -> [[f64; 4]; 4] {
    let base = Dual::<4>::inputs(v);
    if n == 1 {
        return base.map(|e| e.d);
    }
    let (zero, one) = (Dual::<4>::constant(0.0), Dual::<4>::constant(1.0));
    let mut result: DualMatrix = [one, zero, zero, one];
    let (mut power, mut remaining) = (base, n);
    while remaining > 0 {
        if remaining & 1 != 0 {
            result = dual_product(&power, &result);
        }
        remaining >>= 1;
        if remaining > 0 {
            power = dual_product(&power, &power);
        }
    }
    result.map(|e| e.d)
}

fn matrix_power_core<T: Float>(
    x: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    n: u32,
    full: bool,
) -> Cores<T, 4, 4> {
    let spec = Spec {
        names: MATRIX_NAMES,
        positive: [false; 4],
        edge: [0.0; 4],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| power_dual(v, n),
        elements(matrix_power(matrix_of(&x, 0), n)),
        x,
        s,
        r,
        full,
    )
}

fn measured_matrix<T: Float>(m: RayMatrix<Measured<T>>) -> ([T; 4], [T; 4]) {
    split_measured([m.a, m.b, m.c, m.d])
}

fn join8<T: Float>(a: ([T; 4], [T; 4]), b: ([T; 4], [T; 4])) -> ([T; 8], [T; 8]) {
    let [a0, a1, a2, a3] = a.0;
    let [b0, b1, b2, b3] = b.0;
    let [s0, s1, s2, s3] = a.1;
    let [t0, t1, t2, t3] = b.1;
    (
        [a0, a1, a2, a3, b0, b1, b2, b3],
        [s0, s1, s2, s3, t0, t1, t2, t3],
    )
}

/// The result of [`compose`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`compose`]; each of the 8 real elements (`second` then
/// `first`, each in the order `a`, `b`, `c`, `d`) is one [`Measured`]. The value is the plain result,
/// bit for bit. There is no seam and no range edge.
///
/// # Usage
/// Use the plain call when no element has an uncertainty; use this form to pass measured elements.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::BadStdDev`] for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::compose_u;
/// use ricemath_paraxial::RayMatrix;
/// use ricemath_paraxial::uncertain::Measured;
/// let m = |a: f64, b: f64, c: f64, d: f64| {
///     let e = |v: f64| Measured::new(v, 0.0).unwrap();
///     RayMatrix::new(e(a), e(b), e(c), e(d))
/// };
/// let r = compose_u(m(1.0, 2.0, 3.0, 4.0), m(5.0, 6.0, 7.0, 8.0)).unwrap();
/// assert_eq!(r[0].unwrap().value, 19.0);
/// ```
///
/// # See also
/// [`compose`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `compose`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn compose_u<T: Float>(
    second: RayMatrix<Measured<T>>,
    first: RayMatrix<Measured<T>>,
) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = join8(measured_matrix(second), measured_matrix(first));
    compose_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`compose`] with the full gradient. The inputs are the 8 elements (`second`, then
/// `first`, each `a`, `b`, `c`, `d`); the outputs are `a`, `b`, `c`, `d` of the product. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`compose_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::compose_propagate;
/// let p = compose_propagate([1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], [0.0; 8], None).unwrap();
/// assert_eq!(p.gradient[0][4], 1.0);
/// ```
///
/// # See also
/// [`compose`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `compose`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn compose_propagate<T: Float>(
    values: [T; 8],
    std_devs: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
) -> Result<PropagatedMany<T, 8, 4>, UncertainError> {
    compose_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`determinant`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same input as [`determinant`]; each of the 4 elements is one [`Measured`]. The value is the plain
/// result, bit for bit. There is no seam.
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
/// use ricemath_paraxial::matrix::determinant_u;
/// use ricemath_paraxial::RayMatrix;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.1).unwrap();
/// let r = determinant_u(RayMatrix::new(e(1.0), e(2.0), e(3.0), e(4.0))).unwrap();
/// assert_eq!(r.value, -2.0);
/// ```
///
/// # See also
/// [`determinant`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `determinant`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn determinant_u<T: Float>(m: RayMatrix<Measured<T>>) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = measured_matrix(m);
    determinant_core(x, s, None, false).map(|p| p.output)
}

/// The result of [`determinant`] with the full gradient (`[d, -c, -b, a]`). Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`determinant_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::determinant_propagate;
/// let p = determinant_propagate([1.0_f64, 2.0, 3.0, 4.0], [0.0; 4], None).unwrap();
/// assert_eq!(p.gradient, [4.0, -3.0, -2.0, 1.0]);
/// ```
///
/// # See also
/// [`determinant`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `determinant`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn determinant_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    determinant_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`trace_ray`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs as [`trace_ray`]; each of the 4 matrix elements and the 2 ray numbers (height, slope)
/// is one [`Measured`]. The outputs are the height and the slope of the traced ray. There is no seam.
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
/// use ricemath_paraxial::matrix::trace_ray_u;
/// use ricemath_paraxial::{Ray, RayMatrix};
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.1).unwrap();
/// let m = RayMatrix::new(e(1.0), e(2.0), e(3.0), e(4.0));
/// let r = trace_ray_u(m, Ray::new(e(1.0), e(1.0))).unwrap();
/// assert_eq!(r[0].unwrap().value, 3.0);
/// ```
///
/// # See also
/// [`trace_ray`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `trace_ray`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn trace_ray_u<T: Float>(
    m: RayMatrix<Measured<T>>,
    ray: Ray<Measured<T>>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured([m.a, m.b, m.c, m.d, ray.height, ray.slope]);
    trace_ray_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`trace_ray`] with the full gradient. Inputs: `a`, `b`, `c`, `d`, height, slope. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`trace_ray_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::trace_ray_propagate;
/// let p = trace_ray_propagate([1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], [0.0; 6], None).unwrap();
/// assert_eq!(p.gradient[0], [5.0, 6.0, 0.0, 0.0, 1.0, 2.0]);
/// ```
///
/// # See also
/// [`trace_ray`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `trace_ray`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn trace_ray_propagate<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PropagatedMany<T, 6, 2>, UncertainError> {
    trace_ray_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`matrix_power`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// The 4 elements of `m` are [`Measured`]; the integer `n` is exact. The polynomial of each `n` has
/// no seam. The derivatives follow the squaring steps of the plain call.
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
/// use ricemath_paraxial::matrix::matrix_power_u;
/// use ricemath_paraxial::RayMatrix;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = |v: f64| Measured::new(v, 0.1).unwrap();
/// let r = matrix_power_u(RayMatrix::new(e(1.0), e(1.0), e(0.0), e(1.0)), 3).unwrap();
/// assert_eq!(r[1].unwrap().value, 3.0);
/// ```
///
/// # See also
/// [`matrix_power`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `matrix_power`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn matrix_power_u<T: Float>(
    m: RayMatrix<Measured<T>>,
    n: u32,
) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = measured_matrix(m);
    matrix_power_core(x, s, None, n, false).map(|p| p.outputs)
}

/// The result of [`matrix_power`] with the full gradient. Use it for the gradient or linked inputs.
///
/// # Usage
/// Use this form for the gradient or for linked inputs.
///
/// # Errors
/// As [`matrix_power_u`]; [`UncertainError::BadCorrelation`] for a bad correlation matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::matrix_power_propagate;
/// let p = matrix_power_propagate([1.0_f64, 1.0, 0.0, 1.0], [0.0; 4], None, 3).unwrap();
/// assert_eq!(p.gradient[1], [3.0, 3.0, 1.0, 3.0]);
/// ```
///
/// # See also
/// [`matrix_power`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `matrix_power`.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn matrix_power_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    n: u32,
) -> Result<PropagatedMany<T, 4, 4>, UncertainError> {
    matrix_power_core(values, std_devs, correlation.as_ref(), n, true)
}
