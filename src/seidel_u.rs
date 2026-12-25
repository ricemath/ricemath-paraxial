//! Numbers with an uncertainty for the functions of `seidel` (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact (forward mode through the formula
//! of the plain function); the value is the result of the plain function, bit for bit. These items
//! are re-exported from `crate::seidel`.

use crate::dual::Dual;
use crate::error::Error;
use crate::float::Float;
use crate::seidel::{best_form_shape, stop_shift_seidel, surface_seidel, thin_lens_seidel};
use crate::types::{Ray, SeidelSums};
use crate::uncertain::{Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError};
use crate::uncertain_many::{Spec, run_many, single, split_measured};

type Cores<T, const N: usize, const M: usize> = Result<PropagatedMany<T, N, M>, UncertainError>;

fn sums<T: Float>(r: Result<SeidelSums<T>, Error>) -> Result<[T; 5], Error> {
    r.map(|s| [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion])
}

fn rows<const N: usize>(o: [Dual<N>; 5]) -> [[f64; N]; 5] {
    o.map(|x| x.d)
}

fn surface_seidel_core<T: Float>(
    x: [T; 7],
    s: [T; 7],
    r: Option<&[[T; 7]; 7]>,
    full: bool,
) -> Cores<T, 7, 5> {
    let spec = Spec {
        names: [
            "curvature",
            "index_before",
            "index_after",
            "marginal_height",
            "marginal_slope",
            "chief_height",
            "chief_slope",
        ],
        positive: [false, true, true, false, false, false, false],
        edge: [0.0; 7],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [c, n, n2, h, u, hb, ub] = Dual::<7>::inputs(v);
            let a = n.mul(h.mul(c).add(u));
            let ab = n.mul(hb.mul(c).add(ub));
            let nn = n.mul(n2);
            let dn = n.sub(n2).div(nn);
            let dn2 = n.sub(n2).mul(n.add(n2)).div(nn.mul(nn));
            let du = a.mul(dn2).sub(h.mul(c).mul(dn));
            let lag = ab.mul(h).sub(a.mul(hb));
            let hab = h.mul(ab);
            let zero = Dual::constant(0.0);
            rows([
                zero.sub(a.mul(a).mul(h).mul(du)),
                zero.sub(a.mul(ab).mul(h).mul(du)),
                zero.sub(ab.mul(ab).mul(h).mul(du)),
                zero.sub(lag.mul(lag).mul(c).mul(dn)),
                ab.mul(hb)
                    .mul(c)
                    .mul(hab.add(hab).sub(hb.mul(a)))
                    .mul(dn)
                    .sub(ab.mul(ab).mul(ab).mul(h).mul(dn2)),
            ])
        },
        sums(surface_seidel(
            x[0],
            x[1],
            x[2],
            Ray::new(x[3], x[4]),
            Ray::new(x[5], x[6]),
        )),
        x,
        s,
        r,
        full,
    )
}

fn stop_shift_seidel_core<T: Float>(
    x: [T; 6],
    s: [T; 6],
    r: Option<&[[T; 6]; 6]>,
    full: bool,
) -> Cores<T, 6, 5> {
    let spec = Spec {
        names: [
            "spherical",
            "coma",
            "astigmatism",
            "petzval",
            "distortion",
            "e",
        ],
        positive: [false; 6],
        edge: [0.0; 6],
        pole: None,
    };
    let plain = stop_shift_seidel(
        SeidelSums {
            spherical: x[0],
            coma: x[1],
            astigmatism: x[2],
            petzval: x[3],
            distortion: x[4],
        },
        x[5],
    );
    run_many(
        &spec,
        |v, _| {
            let [s0, s1, s2, s3, s4, e] = Dual::<6>::inputs(v);
            let (two, three) = (Dual::constant(2.0), Dual::constant(3.0));
            let e2 = e.mul(e);
            rows([
                s0,
                s1.add(e.mul(s0)),
                s2.add(two.mul(e).mul(s1)).add(e2.mul(s0)),
                s3,
                s4.add(e.mul(three.mul(s2).add(s3)))
                    .add(three.mul(e2).mul(s1))
                    .add(e2.mul(e).mul(s0)),
            ])
        },
        sums(plain),
        x,
        s,
        r,
        full,
    )
}

fn thin_lens_seidel_core<T: Float>(
    x: [T; 6],
    s: [T; 6],
    r: Option<&[[T; 6]; 6]>,
    full: bool,
) -> Cores<T, 6, 5> {
    let spec = Spec {
        names: [
            "power",
            "lens_index",
            "shape",
            "position",
            "height",
            "lagrange",
        ],
        positive: [false, true, false, false, false, false],
        edge: [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [power, n, shape, pos, height, lag] = Dual::<6>::inputs(v);
            let one = Dual::constant(1.0);
            let (two, three, four) = (
                Dual::constant(2.0),
                Dual::constant(3.0),
                Dual::constant(4.0),
            );
            let d = n.sub(one);
            let ratio = n.div(d);
            let hp = height.mul(height).mul(power);
            let t1 = ratio.mul(ratio);
            let t2 = n.add(two).div(n.mul(d).mul(d)).mul(shape).mul(shape);
            let t3 = four.mul(n.add(one)).div(n.mul(d)).mul(shape).mul(pos);
            let t4 = three.mul(n).add(two).div(n).mul(pos).mul(pos);
            let bracket = t1.add(t2).add(t3).add(t4);
            let coma_in = n
                .add(one)
                .div(n.mul(d))
                .mul(shape)
                .add(two.mul(n).add(one).div(n).mul(pos));
            rows([
                hp.mul(hp).mul(power).mul(bracket.div(four)),
                hp.mul(power).mul(lag).k(0.5).mul(coma_in),
                lag.mul(lag).mul(power),
                lag.mul(lag).mul(power).div(n),
                Dual::constant(0.0),
            ])
        },
        sums(thin_lens_seidel(x[0], x[1], x[2], x[3], x[4], x[5])),
        x,
        s,
        r,
        full,
    )
}

fn best_form_shape_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Cores<T, 2, 1> {
    let spec = Spec {
        names: ["lens_index", "position"],
        positive: [true, false],
        edge: [1.0, 0.0],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [n, p] = v;
            // -2 (n - 1) (n + 1) / (n + 2) * p
            let q = (n + 1.0) / (n + 2.0);
            let dq = 1.0 / ((n + 2.0) * (n + 2.0));
            [[-2.0 * p * (q + (n - 1.0) * dq), -2.0 * (n - 1.0) * q]]
        },
        best_form_shape(x[0], x[1]).map(|v| [v]),
        x,
        s,
        r,
        full,
    )
}

/// The result of [`surface_seidel`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`surface_seidel`]; each real input is one [`Measured`]. This is the Seidel sums of one refracting surface. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::seidel::surface_seidel_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = surface_seidel_u(Measured::new(10.0_f64, 0.1).unwrap(), Measured::exact(1.0), Measured::exact(1.5), Measured::exact(0.01), Measured::exact(0.0), Measured::exact(0.0), Measured::exact(0.1)).unwrap();
/// assert!(r[0].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`surface_seidel`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `surface_seidel`.
/// Source not complete yet: same as `surface_seidel`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn surface_seidel_u<T: Float>(
    curvature: Measured<T>,
    index_before: Measured<T>,
    index_after: Measured<T>,
    marginal_height: Measured<T>,
    marginal_slope: Measured<T>,
    chief_height: Measured<T>,
    chief_slope: Measured<T>,
) -> Result<[Field<T>; 5], UncertainError> {
    let (x, s) = split_measured([
        curvature,
        index_before,
        index_after,
        marginal_height,
        marginal_slope,
        chief_height,
        chief_slope,
    ]);
    surface_seidel_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`surface_seidel`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`surface_seidel`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`surface_seidel_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::seidel::surface_seidel_propagate;
/// let p = surface_seidel_propagate([10.0_f64, 1.0, 1.5, 0.01, 0.0, 0.0, 0.1], [0.0; 7], None).unwrap();
/// assert!(p.gradient[0].iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
/// [`surface_seidel`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `surface_seidel`.
/// Source not complete yet: same as `surface_seidel`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn surface_seidel_propagate<T: Float>(
    values: [T; 7],
    std_devs: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<PropagatedMany<T, 7, 5>, UncertainError> {
    surface_seidel_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`stop_shift_seidel`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`stop_shift_seidel`]; each real input is one [`Measured`]. This is the Seidel sums after a shift of the stop. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::seidel::stop_shift_seidel_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = stop_shift_seidel_u(Measured::exact(1.0_f64), Measured::exact(0.5), Measured::exact(0.2), Measured::exact(0.1), Measured::exact(0.0), Measured::new(0.5, 0.01).unwrap()).unwrap();
/// assert!(r[1].unwrap().std_dev > 0.0 && r[0].unwrap().std_dev == 0.0);
/// ```
///
/// # See also
/// [`stop_shift_seidel`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `stop_shift_seidel`.
/// Source not complete yet: same as `stop_shift_seidel`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn stop_shift_seidel_u<T: Float>(
    spherical: Measured<T>,
    coma: Measured<T>,
    astigmatism: Measured<T>,
    petzval: Measured<T>,
    distortion: Measured<T>,
    e: Measured<T>,
) -> Result<[Field<T>; 5], UncertainError> {
    let (x, s) = split_measured([spherical, coma, astigmatism, petzval, distortion, e]);
    stop_shift_seidel_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`stop_shift_seidel`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`stop_shift_seidel`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`stop_shift_seidel_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::seidel::stop_shift_seidel_propagate;
/// let p = stop_shift_seidel_propagate([1.0_f64, 0.5, 0.2, 0.1, 0.0, 0.5], [0.0; 6], None).unwrap();
/// assert_eq!(p.gradient[1][5], 1.0);
/// ```
///
/// # See also
/// [`stop_shift_seidel`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `stop_shift_seidel`.
/// Source not complete yet: same as `stop_shift_seidel`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn stop_shift_seidel_propagate<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PropagatedMany<T, 6, 5>, UncertainError> {
    stop_shift_seidel_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`thin_lens_seidel`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`thin_lens_seidel`]; each real input is one [`Measured`]. This is the Seidel sums of a thin lens. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::seidel::thin_lens_seidel_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = thin_lens_seidel_u(Measured::exact(10.0_f64), Measured::exact(1.5), Measured::new(0.5, 0.01).unwrap(), Measured::exact(0.0), Measured::exact(0.01), Measured::exact(0.001)).unwrap();
/// assert!(r[0].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`thin_lens_seidel`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thin_lens_seidel`.
/// Source not complete yet: same as `thin_lens_seidel`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn thin_lens_seidel_u<T: Float>(
    power: Measured<T>,
    lens_index: Measured<T>,
    shape: Measured<T>,
    position: Measured<T>,
    height: Measured<T>,
    lagrange: Measured<T>,
) -> Result<[Field<T>; 5], UncertainError> {
    let (x, s) = split_measured([power, lens_index, shape, position, height, lagrange]);
    thin_lens_seidel_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`thin_lens_seidel`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`thin_lens_seidel`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`thin_lens_seidel_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::seidel::thin_lens_seidel_propagate;
/// let p = thin_lens_seidel_propagate([10.0_f64, 1.5, 0.5, 0.0, 0.01, 0.001], [0.0; 6], None).unwrap();
/// assert!(p.gradient[2].iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
/// [`thin_lens_seidel`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `thin_lens_seidel`.
/// Source not complete yet: same as `thin_lens_seidel`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn thin_lens_seidel_propagate<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PropagatedMany<T, 6, 5>, UncertainError> {
    thin_lens_seidel_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`best_form_shape`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`best_form_shape`]; each real input is one [`Measured`]. This is the shape of a thin lens with least spherical aberration. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::seidel::best_form_shape_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = best_form_shape_u(Measured::new(1.5_f64, 0.01).unwrap(), Measured::exact(0.0)).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # See also
/// [`best_form_shape`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `best_form_shape`.
/// Source not complete yet: same as `best_form_shape`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn best_form_shape_u<T: Float>(
    lens_index: Measured<T>,
    position: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split_measured([lens_index, position]);
    best_form_shape_core(x, s, None, false)
        .and_then(single)
        .map(|p| p.output)
}

/// The result of [`best_form_shape`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`best_form_shape`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`best_form_shape_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::seidel::best_form_shape_propagate;
/// let p = best_form_shape_propagate([1.5_f64, 0.5], [0.0; 2], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
/// [`best_form_shape`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `best_form_shape`.
/// Source not complete yet: same as `best_form_shape`, which is in this list.
///
/// # Further reading
///
/// [Seidel aberrations](https://en.wikipedia.org/wiki/Optical_aberration) on English Wikipedia.
pub fn best_form_shape_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    best_form_shape_core(values, std_devs, correlation.as_ref(), true).and_then(single)
}
