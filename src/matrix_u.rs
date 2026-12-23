//! Numbers with an uncertainty for the functions of `matrix` (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact; the value is the result of the
//! plain function, bit for bit. These items are re-exported from `crate::matrix`.

use crate::error::Error;
use crate::float::Float;
use crate::matrix::{
    curved_interface, curved_mirror, grin_medium, propagation, real_refract, real_transfer,
    thin_lens,
};
use crate::types::{Ray, RayMatrix};
use crate::uncertain::{Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError};
use crate::uncertain_many::{Spec, run_many, single, split_measured};

type Cores<T, const N: usize, const M: usize> = Result<PropagatedMany<T, N, M>, UncertainError>;

fn elements<T: Float>(m: Result<RayMatrix<T>, Error>) -> Result<[T; 4], Error> {
    m.map(|m| [m.a, m.b, m.c, m.d])
}

fn rays<T: Float>(r: Result<Ray<T>, Error>) -> Result<[T; 2], Error> {
    r.map(|r| [r.height, r.slope])
}

fn propagation_core<T: Float>(
    x: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    full: bool,
) -> Cores<T, 1, 4> {
    let spec = Spec {
        names: ["distance"],
        positive: [false],
        edge: [0.0],
        pole: None,
    };
    run_many(
        &spec,
        |_, _| [[0.0], [1.0], [0.0], [0.0]],
        elements(propagation(x[0])),
        x,
        s,
        r,
        full,
    )
}

fn thin_lens_core<T: Float>(
    x: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    full: bool,
) -> Cores<T, 1, 4> {
    let spec = Spec {
        names: ["focal_length"],
        positive: [false],
        edge: [0.0],
        pole: Some(|v| (v[0], [1.0])),
    };
    run_many(
        &spec,
        |v, _| [[0.0], [0.0], [1.0 / (v[0] * v[0])], [0.0]],
        elements(thin_lens(x[0])),
        x,
        s,
        r,
        full,
    )
}

fn curved_mirror_core<T: Float>(
    x: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    full: bool,
) -> Cores<T, 1, 4> {
    let spec = Spec {
        names: ["curvature"],
        positive: [false],
        edge: [0.0],
        pole: None,
    };
    run_many(
        &spec,
        |_, _| [[0.0], [0.0], [-2.0], [0.0]],
        elements(curved_mirror(x[0])),
        x,
        s,
        r,
        full,
    )
}

fn curved_interface_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Cores<T, 3, 4> {
    let spec = Spec {
        names: ["curvature", "index_before", "index_after"],
        positive: [false, true, true],
        edge: [0.0; 3],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [k, n1, n2] = v;
            [
                [0.0; 3],
                [0.0; 3],
                [(n1 - n2) / n2, k / n2, -k * n1 / (n2 * n2)],
                [0.0, 1.0 / n2, -n1 / (n2 * n2)],
            ]
        },
        elements(curved_interface(x[0], x[1], x[2])),
        x,
        s,
        r,
        full,
    )
}

fn grin_medium_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Cores<T, 2, 4> {
    let spec = Spec {
        names: ["length", "gradient"],
        positive: [false, true],
        edge: [0.0; 2],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| {
            let [l, g] = v;
            let z = g * l;
            let (sn, cs) = (libm::sin(z), libm::cos(z));
            // d/dg of sin(z)/g; a series where z is small (the seam at gradient 0 is smooth).
            let db = if z.abs() < 1e-3 {
                l * l * z * (-1.0 / 3.0 + z * z / 30.0)
            } else {
                (z * cs - sn) / (g * g)
            };
            [
                [-g * sn, -l * sn],
                [cs, db],
                [-g * g * cs, -sn - z * cs],
                [-g * sn, -l * sn],
            ]
        },
        elements(grin_medium(x[0], x[1])),
        x,
        s,
        r,
        full,
    )
}

fn real_transfer_core<T: Float>(
    x: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Cores<T, 3, 2> {
    let spec = Spec {
        names: ["distance", "height", "slope"],
        positive: [false; 3],
        edge: [0.0; 3],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| [[v[2], 1.0, v[0]], [0.0, 0.0, 1.0]],
        rays(real_transfer(x[0], Ray::new(x[1], x[2]))),
        x,
        s,
        r,
        full,
    )
}

/// A value with its derivatives with respect to the five inputs of `real_refract`.
#[derive(Clone, Copy)]
struct Dual {
    v: f64,
    d: [f64; 5],
}

impl Dual {
    fn constant(v: f64) -> Self {
        Self { v, d: [0.0; 5] }
    }

    fn input(v: f64, i: usize) -> Self {
        let mut d = [0.0; 5];
        if let Some(slot) = d.get_mut(i) {
            *slot = 1.0;
        }
        Self { v, d }
    }

    /// `v` with the derivative `a * self.d + b * other.d`.
    fn comb(self, other: Self, a: f64, b: f64, v: f64) -> Self {
        let mut d = [0.0; 5];
        for ((out, x), y) in d.iter_mut().zip(self.d).zip(other.d) {
            *out = a * x + b * y;
        }
        Self { v, d }
    }

    fn add(self, o: Self) -> Self {
        self.comb(o, 1.0, 1.0, self.v + o.v)
    }

    fn sub(self, o: Self) -> Self {
        self.comb(o, 1.0, -1.0, self.v - o.v)
    }

    fn mul(self, o: Self) -> Self {
        self.comb(o, o.v, self.v, self.v * o.v)
    }

    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        self.comb(o, 1.0 / o.v, -q / o.v, q)
    }

    fn sqrt(self) -> Self {
        let q = Float::sqrt(self.v);
        self.comb(self, 0.5 / q, 0.0, q)
    }
}

/// The derivatives of the refracted ray `[height, slope]`, from the steps of `real_refract`.
/// Inputs: `[curvature, index_before, index_after, height, slope]`.
fn refract_dual(v: [f64; 5]) -> [[f64; 5]; 2] {
    let one = Dual::constant(1.0);
    let [c, n1, n2, y, t] = [
        Dual::input(v[0], 0),
        Dual::input(v[1], 1),
        Dual::input(v[2], 2),
        Dual::input(v[3], 3),
        Dual::input(v[4], 4),
    ];
    let m = one.div(one.add(t.mul(t)).sqrt());
    let l = t.mul(m);
    let cy = c.mul(y);
    let b = m.sub(cy.mul(l));
    let disc = b.mul(b).sub(cy.mul(cy));
    let s = cy.mul(y).div(b.add(disc.sqrt()));
    let (py, pz) = (y.add(s.mul(l)), s.mul(m));
    let (ny, nz) = (Dual::constant(0.0).sub(c.mul(py)), one.sub(c.mul(pz)));
    let cos_i = l.mul(ny).add(m.mul(nz));
    let sin_i = l.mul(nz).sub(m.mul(ny));
    let mu = n1.div(n2);
    let k = one.sub(mu.mul(mu).mul(sin_i.mul(sin_i)));
    let cos_r = k.sqrt();
    let g = n2
        .sub(n1)
        .mul(n2.add(n1))
        .div(n2.mul(n2))
        .div(cos_r.add(mu.mul(cos_i)));
    let (dy, dz) = (mu.mul(l).add(g.mul(ny)), mu.mul(m).add(g.mul(nz)));
    let slope = dy.div(dz);
    let h = py.sub(pz.mul(slope));
    [h.d, slope.d]
}

fn real_refract_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Cores<T, 5, 2> {
    let spec = Spec {
        names: [
            "curvature",
            "index_before",
            "index_after",
            "height",
            "slope",
        ],
        positive: [false, true, true, false, false],
        edge: [0.0; 5],
        pole: None,
    };
    run_many(
        &spec,
        |v, _| refract_dual(v),
        rays(real_refract(x[0], x[1], x[2], Ray::new(x[3], x[4]))),
        x,
        s,
        r,
        full,
    )
}

/// The result of [`propagation`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`propagation`]; each real input is one [`Measured`]. This is the matrix of free propagation. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::propagation_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = propagation_u(Measured::new(0.1_f64, 1e-3).unwrap()).unwrap();
/// let [_, b, _, _] = r; assert!((b.unwrap().std_dev - 1e-3).abs() < 1e-15);
/// ```
///
/// # See also
/// [`propagation`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn propagation_u<T: Float>(distance: Measured<T>) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = split_measured([distance]);
    propagation_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`propagation`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`propagation`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`propagation_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::propagation_propagate;
/// let p = propagation_propagate([0.1_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.gradient[1], [1.0]);
/// ```
///
/// # See also
/// [`propagation`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn propagation_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<PropagatedMany<T, 1, 4>, UncertainError> {
    propagation_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`thin_lens`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`thin_lens`]; each real input is one [`Measured`]. This is the matrix of a thin lens. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::thin_lens_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = thin_lens_u(Measured::new(0.1_f64, 1e-3).unwrap()).unwrap();
/// let [_, _, c, _] = r; assert!(c.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`thin_lens`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn thin_lens_u<T: Float>(focal_length: Measured<T>) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = split_measured([focal_length]);
    thin_lens_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`thin_lens`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`thin_lens`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`thin_lens_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::thin_lens_propagate;
/// let p = thin_lens_propagate([0.1_f64], [0.0; 1], None).unwrap();
/// assert!((p.gradient[2][0] - 100.0).abs() < 1e-9);
/// ```
///
/// # See also
/// [`thin_lens`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn thin_lens_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<PropagatedMany<T, 1, 4>, UncertainError> {
    thin_lens_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`curved_mirror`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`curved_mirror`]; each real input is one [`Measured`]. This is the matrix of a curved mirror. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::curved_mirror_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = curved_mirror_u(Measured::new(2.0_f64, 0.01).unwrap()).unwrap();
/// let [_, _, c, _] = r; assert!((c.unwrap().std_dev - 0.02).abs() < 1e-15);
/// ```
///
/// # See also
/// [`curved_mirror`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn curved_mirror_u<T: Float>(curvature: Measured<T>) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = split_measured([curvature]);
    curved_mirror_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`curved_mirror`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`curved_mirror`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`curved_mirror_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::curved_mirror_propagate;
/// let p = curved_mirror_propagate([2.0_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.gradient[2], [-2.0]);
/// ```
///
/// # See also
/// [`curved_mirror`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn curved_mirror_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<PropagatedMany<T, 1, 4>, UncertainError> {
    curved_mirror_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`curved_interface`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`curved_interface`]; each real input is one [`Measured`]. This is the matrix of a curved refracting surface. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::curved_interface_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = curved_interface_u(Measured::new(2.0_f64, 0.01).unwrap(), Measured::exact(1.0), Measured::exact(1.5)).unwrap();
/// let [_, _, c, d] = r; assert!(c.unwrap().std_dev > 0.0 && d.is_ok());
/// ```
///
/// # See also
/// [`curved_interface`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn curved_interface_u<T: Float>(
    curvature: Measured<T>,
    index_before: Measured<T>,
    index_after: Measured<T>,
) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = split_measured([curvature, index_before, index_after]);
    curved_interface_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`curved_interface`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`curved_interface`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`curved_interface_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::curved_interface_propagate;
/// let p = curved_interface_propagate([2.0_f64, 1.0, 1.5], [0.0; 3], None).unwrap();
/// assert!((p.gradient[3][1] - 1.0 / 1.5).abs() < 1e-15);
/// ```
///
/// # See also
/// [`curved_interface`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn curved_interface_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<PropagatedMany<T, 3, 4>, UncertainError> {
    curved_interface_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`grin_medium`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`grin_medium`]; each real input is one [`Measured`]. This is the matrix of a graded-index medium. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::grin_medium_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = grin_medium_u(Measured::new(0.1_f64, 1e-3).unwrap(), Measured::exact(2.0)).unwrap();
/// assert!(r.iter().all(|f| f.is_ok()));
/// ```
///
/// # See also
/// [`grin_medium`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn grin_medium_u<T: Float>(
    length: Measured<T>,
    gradient: Measured<T>,
) -> Result<[Field<T>; 4], UncertainError> {
    let (x, s) = split_measured([length, gradient]);
    grin_medium_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`grin_medium`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`grin_medium`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`grin_medium_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::grin_medium_propagate;
/// let p = grin_medium_propagate([0.1_f64, 2.0], [0.0; 2], None).unwrap();
/// assert!((p.gradient[1][0] - (0.2_f64).cos()).abs() < 1e-15);
/// ```
///
/// # See also
/// [`grin_medium`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn grin_medium_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<PropagatedMany<T, 2, 4>, UncertainError> {
    grin_medium_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`real_transfer`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`real_transfer`]; each real input is one [`Measured`]. This is the transfer of a real ray through free space. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::real_transfer_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = real_transfer_u(Measured::new(0.1_f64, 1e-3).unwrap(), Measured::exact(0.01), Measured::exact(0.2)).unwrap();
/// let [h, s] = r; assert!((h.unwrap().std_dev - 2e-4).abs() < 1e-15 && s.unwrap().std_dev == 0.0);
/// ```
///
/// # See also
/// [`real_transfer`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn real_transfer_u<T: Float>(
    distance: Measured<T>,
    height: Measured<T>,
    slope: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured([distance, height, slope]);
    real_transfer_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`real_transfer`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`real_transfer`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`real_transfer_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::real_transfer_propagate;
/// let p = real_transfer_propagate([0.1_f64, 0.01, 0.2], [0.0; 3], None).unwrap();
/// assert_eq!(p.gradient[0], [0.2, 1.0, 0.1]);
/// ```
///
/// # See also
/// [`real_transfer`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn real_transfer_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<PropagatedMany<T, 3, 2>, UncertainError> {
    real_transfer_core(values, std_devs, correlation.as_ref(), true)
}

/// The result of [`real_refract`], with measured inputs.
/// Use it when the inputs are measured with an uncertainty.
///
/// Same inputs, in the same order, as [`real_refract`]; each real input is one [`Measured`]. This is the refraction of a real ray at a spherical surface. The value is the plain result, bit for bit. A `near_limit` warning names an input within 2 standard deviations of the edge of its range.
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
/// use ricemath_paraxial::matrix::real_refract_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let r = real_refract_u(Measured::new(10.0_f64, 0.1).unwrap(), Measured::exact(1.0), Measured::exact(1.5), Measured::exact(0.01), Measured::exact(0.05)).unwrap();
/// let [h, s] = r; assert!(h.is_ok() && s.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`real_refract`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn real_refract_u<T: Float>(
    curvature: Measured<T>,
    index_before: Measured<T>,
    index_after: Measured<T>,
    height: Measured<T>,
    slope: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (x, s) = split_measured([curvature, index_before, index_after, height, slope]);
    real_refract_core(x, s, None, false).map(|p| p.outputs)
}

/// The result of [`real_refract`] with the full gradient: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`real_refract`]. The gradient holds every partial derivative,
/// also of an exact input. Use it when inputs are linked.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form for the gradient or for
/// linked inputs.
///
/// # Errors
/// As [`real_refract_u`]; [`UncertainError::BadCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
/// ```
/// use ricemath_paraxial::matrix::real_refract_propagate;
/// let p = real_refract_propagate([10.0_f64, 1.0, 1.5, 0.01, 0.05], [0.0; 5], None).unwrap();
/// assert!(p.gradient[1].iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
/// [`real_refract`] is the plain call, with no uncertainty.
///
/// # Further reading
///
/// [Ray transfer matrix analysis](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn real_refract_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<PropagatedMany<T, 5, 2>, UncertainError> {
    real_refract_core(values, std_devs, correlation.as_ref(), true)
}
