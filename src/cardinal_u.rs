//! Numbers with an uncertainty for `system_image`, `matrix_from_cardinal`, `cardinal_points` and
//! `g_parameter` (`_u` and `_propagate` forms).
//!
//! The plain functions do not change. The derivatives are exact (forward-mode derivatives of the
//! plain formula); the value is the plain result, bit for bit. A function with more outputs gives
//! a struct whose fields are each available or have a reason. These items are re-exported from
//! `crate::cardinal` and `crate::cavity`.

use crate::cardinal::{cardinal_points, matrix_from_cardinal, system_image};
use crate::cavity::g_parameter;
use crate::float::Float;
use crate::types::{CardinalPoints, Image, RayMatrix};
use crate::uncertain::{
    Call, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation,
    check_std, finish,
};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value with its partial derivatives with respect to the `N` inputs.
#[derive(Clone, Copy)]
pub(crate) struct D<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}

impl<const N: usize> D<N> {
    pub(crate) fn constant(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    pub(crate) fn input(v: f64, i: usize) -> Self {
        let mut g = [0.0; N];
        if let Some(x) = g.get_mut(i) {
            *x = 1.0;
        }
        Self { v, g }
    }
    fn product(self, o: Self) -> Self {
        let (x, y) = (self.v, o.v);
        Self {
            v: x * y,
            g: self.zip(o, |a, b| a * y + x * b),
        }
    }
    fn quotient(self, o: Self) -> Self {
        let (x, y) = (self.v, o.v);
        Self {
            v: x / y,
            g: self.zip(o, |a, b| (a * y - x * b) / (y * y)),
        }
    }
    pub(crate) fn sqrt(self) -> Self {
        let r = self.v.sqrt();
        Self {
            v: r,
            g: self.g.map(|a| a / (2.0 * r)),
        }
    }
    pub(crate) fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    pub(crate) fn atan2(self, x: Self) -> Self {
        let d = x.v * x.v + self.v * self.v;
        Self {
            v: libm::atan2(self.v, x.v),
            g: self.zip(x, |dy, dx| (x.v * dy - self.v * dx) / d),
        }
    }
    fn zip(self, o: Self, f: impl Fn(f64, f64) -> f64) -> [f64; N] {
        let mut g = [0.0; N];
        for ((out, a), b) in g.iter_mut().zip(self.g).zip(o.g) {
            *out = f(a, b);
        }
        g
    }
}

impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            g: self.zip(o, |a, b| a + b),
        }
    }
}
impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            g: self.zip(o, |a, b| a - b),
        }
    }
}
impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.product(o)
    }
}
impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        self.quotient(o)
    }
}
impl<const N: usize> Neg for D<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            g: self.g.map(|a| -a),
        }
    }
}

/// The inputs as derivative numbers, in order.
pub(crate) fn inputs<const N: usize>(v: [f64; N]) -> [D<N>; N] {
    let mut out = [D::constant(0.0); N];
    for (i, (o, x)) in out.iter_mut().zip(v).enumerate() {
        *o = D::input(x, i);
    }
    out
}

/// The shared data of the outputs of one call.
pub(crate) struct Ctx<'a, const N: usize> {
    pub(crate) x: [f64; N],
    pub(crate) u: [f64; N],
    pub(crate) positive: [bool; N],
    pub(crate) names: [&'static str; N],
    pub(crate) r: Option<&'a [[f64; N]; N]>,
    pub(crate) full: bool,
}

impl<const N: usize> Ctx<'_, N> {
    /// One output: from its plain value and its derivative number to a result.
    pub(crate) fn one<T: Float>(&self, value: T, d: D<N>) -> PropagatedField<T, N> {
        finish(
            &Call {
                value,
                grad: d.g,
                v: self.x,
                u: self.u,
                positive: self.positive,
                names: self.names,
            },
            self.r,
            self.full,
        )
        .map_err(|e| match e {
            UncertainError::Unavailable(a) => a,
            _ => Unavailable {
                reason: "the derivative is not finite",
            },
        })
    }
}

pub(crate) fn field<T: Float, const N: usize>(p: PropagatedField<T, N>) -> Field<T> {
    p.map(|p| p.output)
}

pub(crate) type Checked<const N: usize> = ([f64; N], Option<[[f64; N]; N]>);

pub(crate) fn checked<T: Float, const N: usize>(
    s: [T; N],
    names: [&'static str; N],
    correlation: Option<&[[T; N]; N]>,
) -> Result<Checked<N>, UncertainError> {
    let u = check_std(s, names)?;
    let r = match correlation {
        Some(m) => Some(check_correlation(m)?),
        None => None,
    };
    Ok((u, r))
}

pub(crate) fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (m.map(|input| input.value()), m.map(|input| input.std_dev()))
}

/// The outputs of [`system_image_u`] and [`system_image_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageFields<F> {
    /// The image distance.
    pub distance: F,
    /// The signed magnification.
    pub magnification: F,
}

/// The outputs of [`cardinal_points_u`] and [`cardinal_points_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardinalPointsFields<F> {
    /// The power.
    pub power: F,
    /// The front focal point.
    pub front_focal_point: F,
    /// The back focal point.
    pub back_focal_point: F,
    /// The front principal point.
    pub front_principal_point: F,
    /// The back principal point.
    pub back_principal_point: F,
    /// The front nodal point.
    pub front_nodal_point: F,
    /// The back nodal point.
    pub back_nodal_point: F,
}

/// The outputs of [`matrix_from_cardinal_u`] and [`matrix_from_cardinal_propagate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatrixFields<F> {
    /// The element `A`.
    pub a: F,
    /// The element `B`.
    pub b: F,
    /// The element `C`.
    pub c: F,
    /// The element `D`.
    pub d: F,
}

/// The result of a `_propagate` output: the output with its gradient, or the reason.
pub type PropagatedField<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

const SYSTEM_IMAGE_NAMES: [&str; 5] = ["m.a", "m.b", "m.c", "m.d", "object_distance"];

fn system_image_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<ImageFields<PropagatedField<T, 5>>, UncertainError> {
    let (u, rr) = checked(s, SYSTEM_IMAGE_NAMES, r)?;
    let image: Image<T> = system_image(RayMatrix::new(x[0], x[1], x[2], x[3]), x[4])?;
    let xf = x.map(Float::to_f64);
    let [a, b, c, d, s0] = inputs(xf);
    let den = c * s0 + d;
    let ctx = Ctx {
        x: xf,
        u,
        positive: [false; 5],
        names: SYSTEM_IMAGE_NAMES,
        r: rr.as_ref(),
        full,
    };
    Ok(ImageFields {
        distance: ctx.one(image.distance, -(a * s0 + b) / den),
        magnification: ctx.one(image.magnification, (a * d - b * c) / den),
    })
}

/// The image of an object through a system, with measured inputs.
/// Use it when the matrix or the object distance has an uncertainty.
///
/// Same inputs, in the same order, as [`system_image`], with the four matrix elements first; each
/// is a [`Measured`]. Each value is the plain result. A field is unavailable when a derivative is
/// not finite.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cardinal::system_image_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let s = Measured::new(1.0_f64, 0.01).unwrap();
/// // a thin lens of focal length 0.5: a = 1, b = 0, c = -2, d = 1
/// let r = system_image_u([e(1.0), e(0.0), e(-2.0), e(1.0)], s).unwrap();
/// assert_eq!(r.distance.unwrap().value, 1.0);
/// assert!(r.distance.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`system_image`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `system_image`.
///
/// # Further reading
///
/// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn system_image_u<T: Float>(
    m: [Measured<T>; 4],
    object_distance: Measured<T>,
) -> Result<ImageFields<Field<T>>, UncertainError> {
    let (x, s) = split([m[0], m[1], m[2], m[3], object_distance]);
    let r = system_image_core(x, s, None, false)?;
    Ok(ImageFields {
        distance: field(r.distance),
        magnification: field(r.magnification),
    })
}

/// The image with the full gradient of each output: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`system_image_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`system_image_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cardinal::system_image_propagate;
/// let r = system_image_propagate([1.0_f64, 0.0, -2.0, 1.0, 1.0], [0.0; 5], None).unwrap();
/// assert_eq!(r.distance.unwrap().output.value, 1.0);
/// ```
///
/// # See also
/// [`system_image`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `system_image`.
///
/// # Further reading
///
/// [Ray transfer matrices](https://en.wikipedia.org/wiki/Ray_transfer_matrix_analysis) on English Wikipedia.
pub fn system_image_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<ImageFields<PropagatedField<T, 5>>, UncertainError> {
    system_image_core(values, std_devs, correlation.as_ref(), true)
}

const CARDINAL_NAMES: [&str; 6] = ["m.a", "m.b", "m.c", "m.d", "index_in", "index_out"];

fn cardinal_points_core<T: Float>(
    x: [T; 6],
    s: [T; 6],
    r: Option<&[[T; 6]; 6]>,
    full: bool,
) -> Result<CardinalPointsFields<PropagatedField<T, 6>>, UncertainError> {
    let (u, rr) = checked(s, CARDINAL_NAMES, r)?;
    let c: CardinalPoints<T> = cardinal_points(RayMatrix::new(x[0], x[1], x[2], x[3]), x[4], x[5])?;
    let xf = x.map(Float::to_f64);
    let [a, _b, cc, d, n1, n2] = inputs(xf);
    let one = D::constant(1.0);
    let ratio = n1 / n2;
    let ctx = Ctx {
        x: xf,
        u,
        positive: [false, false, false, false, true, true],
        names: CARDINAL_NAMES,
        r: rr.as_ref(),
        full,
    };
    Ok(CardinalPointsFields {
        power: ctx.one(c.power, -(n2 * cc)),
        front_focal_point: ctx.one(c.front_focal_point, d / cc),
        back_focal_point: ctx.one(c.back_focal_point, -(a / cc)),
        front_principal_point: ctx.one(c.front_principal_point, (d - ratio) / cc),
        back_principal_point: ctx.one(c.back_principal_point, (one - a) / cc),
        front_nodal_point: ctx.one(c.front_nodal_point, (d - one) / cc),
        back_nodal_point: ctx.one(c.back_nodal_point, (ratio - a) / cc),
    })
}

/// The cardinal points of a system, with measured inputs.
/// Use it when the matrix or the indices have an uncertainty.
///
/// Same inputs, in the same order, as [`cardinal_points`], with the four matrix elements first;
/// each is a [`Measured`]. A `near_limit` warning names an index whose value minus 2 standard
/// deviations is not positive. A field is unavailable when a derivative is not finite.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses (also an afocal system).
///
/// # Examples
/// ```
/// use ricemath_paraxial::cardinal::cardinal_points_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let c = Measured::new(-2.0_f64, 0.02).unwrap();
/// let r = cardinal_points_u([e(1.0), e(0.0), c, e(1.0)], e(1.0), e(1.0)).unwrap();
/// assert_eq!(r.power.unwrap().value, 2.0);
/// assert!((r.power.unwrap().std_dev - 0.02).abs() < 1e-15);
/// ```
///
/// # See also
/// [`cardinal_points`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `cardinal_points`.
/// Source not complete yet: same as `cardinal_points`, which is in this list.
///
/// # Further reading
///
/// [Cardinal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)) on English Wikipedia.
pub fn cardinal_points_u<T: Float>(
    m: [Measured<T>; 4],
    index_in: Measured<T>,
    index_out: Measured<T>,
) -> Result<CardinalPointsFields<Field<T>>, UncertainError> {
    let (x, s) = split([m[0], m[1], m[2], m[3], index_in, index_out]);
    let r = cardinal_points_core(x, s, None, false)?;
    Ok(CardinalPointsFields {
        power: field(r.power),
        front_focal_point: field(r.front_focal_point),
        back_focal_point: field(r.back_focal_point),
        front_principal_point: field(r.front_principal_point),
        back_principal_point: field(r.back_principal_point),
        front_nodal_point: field(r.front_nodal_point),
        back_nodal_point: field(r.back_nodal_point),
    })
}

/// The cardinal points with the full gradient of each output: `values`, `std_devs` and an
/// optional correlation matrix, in the order of [`cardinal_points_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`cardinal_points_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cardinal::cardinal_points_propagate;
/// let r = cardinal_points_propagate([1.0_f64, 0.0, -2.0, 1.0, 1.0, 1.0], [0.0; 6], None).unwrap();
/// assert_eq!(r.power.unwrap().gradient[2], -1.0);
/// ```
///
/// # See also
/// [`cardinal_points`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `cardinal_points`.
/// Source not complete yet: same as `cardinal_points`, which is in this list.
///
/// # Further reading
///
/// [Cardinal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)) on English Wikipedia.
pub fn cardinal_points_propagate<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<CardinalPointsFields<PropagatedField<T, 6>>, UncertainError> {
    cardinal_points_core(values, std_devs, correlation.as_ref(), true)
}

const MFC_NAMES: [&str; 5] = [
    "power",
    "front_principal_point",
    "back_principal_point",
    "index_in",
    "index_out",
];

fn matrix_from_cardinal_core<T: Float>(
    x: [T; 5],
    s: [T; 5],
    r: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<MatrixFields<PropagatedField<T, 5>>, UncertainError> {
    let (u, rr) = checked(s, MFC_NAMES, r)?;
    let m = matrix_from_cardinal(x[0], x[1], x[2], x[3], x[4])?;
    let xf = x.map(Float::to_f64);
    let [pw, h1, h2, n1, n2] = inputs(xf);
    let one = D::constant(1.0);
    let ratio = n1 / n2;
    let c = -pw / n2;
    let a = one - c * h2;
    let d = ratio + c * h1;
    let b = (a * d - ratio) / c;
    let ctx = Ctx {
        x: xf,
        u,
        positive: [false, false, false, true, true],
        names: MFC_NAMES,
        r: rr.as_ref(),
        full,
    };
    Ok(MatrixFields {
        a: ctx.one(m.a, a),
        b: ctx.one(m.b, b),
        c: ctx.one(m.c, c),
        d: ctx.one(m.d, d),
    })
}

/// A ray matrix from the power and the principal points, with measured inputs.
/// Use it when the key points of the system have an uncertainty.
///
/// Same inputs, in the same order, as [`matrix_from_cardinal`]; each is a [`Measured`]. A
/// `near_limit` warning names an index whose value minus 2 standard deviations is not positive.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses (also zero power).
///
/// # Examples
/// ```
/// use ricemath_paraxial::cardinal::matrix_from_cardinal_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let p = Measured::new(2.0_f64, 0.02).unwrap();
/// let m = matrix_from_cardinal_u(p, e(0.0), e(0.0), e(1.0), e(1.0)).unwrap();
/// assert_eq!(m.c.unwrap().value, -2.0);
/// assert!((m.c.unwrap().std_dev - 0.02).abs() < 1e-15);
/// ```
///
/// # See also
/// [`matrix_from_cardinal`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `matrix_from_cardinal`.
/// Source not complete yet: same as `matrix_from_cardinal`, which is in this list.
///
/// # Further reading
///
/// [Cardinal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)) on English Wikipedia.
pub fn matrix_from_cardinal_u<T: Float>(
    power: Measured<T>,
    front_principal_point: Measured<T>,
    back_principal_point: Measured<T>,
    index_in: Measured<T>,
    index_out: Measured<T>,
) -> Result<MatrixFields<Field<T>>, UncertainError> {
    let (x, s) = split([
        power,
        front_principal_point,
        back_principal_point,
        index_in,
        index_out,
    ]);
    let r = matrix_from_cardinal_core(x, s, None, false)?;
    Ok(MatrixFields {
        a: field(r.a),
        b: field(r.b),
        c: field(r.c),
        d: field(r.d),
    })
}

/// The matrix with the full gradient of each element: `values`, `std_devs` and an optional
/// correlation matrix, in the order of [`matrix_from_cardinal_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`matrix_from_cardinal_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cardinal::matrix_from_cardinal_propagate;
/// let m = matrix_from_cardinal_propagate([2.0_f64, 0.0, 0.0, 1.0, 1.0], [0.0; 5], None).unwrap();
/// assert_eq!(m.c.unwrap().gradient[0], -1.0);
/// ```
///
/// # See also
/// [`matrix_from_cardinal`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `matrix_from_cardinal`.
/// Source not complete yet: same as `matrix_from_cardinal`, which is in this list.
///
/// # Further reading
///
/// [Cardinal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics)) on English Wikipedia.
pub fn matrix_from_cardinal_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<MatrixFields<PropagatedField<T, 5>>, UncertainError> {
    matrix_from_cardinal_core(values, std_devs, correlation.as_ref(), true)
}

fn g_parameter_core<T: Float>(
    x: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    const NAMES: [&str; 2] = ["length", "curvature"];
    let (u, rr) = checked(s, NAMES, r)?;
    let g = g_parameter(x[0], x[1])?;
    let xf = x.map(Float::to_f64);
    let [l, c] = inputs(xf);
    let ctx = Ctx {
        x: xf,
        u,
        positive: [true, false],
        names: NAMES,
        r: rr.as_ref(),
        full,
    };
    ctx.one(g, D::constant(1.0) - l * c)
        .map_err(UncertainError::Unavailable)
}

/// The g parameter of a mirror, with measured inputs.
/// Use it when the length or the curvature has an uncertainty.
///
/// Same inputs, in the same order, as [`g_parameter`]; each is a [`Measured`]. A `near_limit`
/// warning names `length` when its value minus 2 standard deviations is not positive.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::g_parameter_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let l = Measured::new(0.5_f64, 0.01).unwrap();
/// let g = g_parameter_u(l, Measured::exact(1.0)).unwrap();
/// assert_eq!(g.value, 0.5);
/// assert!((g.std_dev - 0.01).abs() < 1e-15);
/// ```
///
/// # See also
/// [`g_parameter`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `g_parameter`.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn g_parameter_u<T: Float>(
    length: Measured<T>,
    curvature: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split([length, curvature]);
    g_parameter_core(x, s, None, false).map(|p| p.output)
}

/// The g parameter with the full gradient: `values`, `std_devs` and an optional correlation
/// matrix, in the order of [`g_parameter_u`].
/// Use it when you also need the gradient or linked inputs.
///
/// # Usage
/// Use the plain call when no input has an uncertainty; use this form to pass measured inputs.
///
/// # Errors
/// As [`g_parameter_u`]; [`UncertainError::BadCorrelation`] for a bad matrix.
///
/// # Examples
/// ```
/// use ricemath_paraxial::cavity::g_parameter_propagate;
/// let p = g_parameter_propagate([0.5_f64, 1.0], [0.0; 2], None).unwrap();
/// assert_eq!(p.gradient, [-1.0, -0.5]);
/// ```
///
/// # See also
/// [`g_parameter`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `g_parameter`.
///
/// # Further reading
///
/// [Optical cavity](https://en.wikipedia.org/wiki/Optical_cavity) on English Wikipedia.
pub fn g_parameter_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    g_parameter_core(values, std_devs, correlation.as_ref(), true)
}
