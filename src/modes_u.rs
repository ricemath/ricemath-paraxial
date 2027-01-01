//! Numbers with an uncertainty for the functions of `modes` (`_u` forms).
//!
//! The plain functions do not change. The value is the result of the plain function, bit for bit.
//! The standard deviation is the first-order rule for independent inputs, with the slopes of
//! `numeric_slope` (central differences, checked from both sides). The orders `l`, `m` and `p` are
//! integers and stay plain arguments. Near a node of a mode the field has no single finite slope
//! in a result: the call then gives an error and never a wrong number. These items are
//! re-exported from `crate::modes`.

use crate::error::Error;
use crate::float::Float;
use crate::modes::{
    elliptical_gauss_amplitude, hermite_gauss_amplitude, hermite_gauss_intensity,
    laguerre_gauss_amplitude, laguerre_gauss_intensity,
};
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError, Warning};

fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([f64; N], [f64; N]) {
    (
        m.map(|v| v.value().to_f64()),
        m.map(|v| v.std_dev().to_f64()),
    )
}

fn pair<T: Float>(
    plain: Result<(T, T), Error>,
    s: ([f64; 2], Option<Warning>),
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (re, im) = plain?;
    let (sd, warning) = s;
    Ok([
        Uncertain {
            value: re,
            std_dev: T::from_f64(sd[0]),
            warning,
        },
        Uncertain {
            value: im,
            std_dev: T::from_f64(sd[1]),
            warning,
        },
    ])
}

fn one<T: Float>(
    plain: Result<T, Error>,
    s: ([f64; 1], Option<Warning>),
) -> Result<Uncertain<T>, UncertainError> {
    Ok(Uncertain {
        value: plain?,
        std_dev: T::from_f64(s.0[0]),
        warning: s.1,
    })
}

const HG: [&str; 6] = ["x", "y", "z", "waist_radius", "wavelength", "index"];
const LG: [&str; 6] = ["r", "phi", "z", "waist_radius", "wavelength", "index"];
const EG: [&str; 9] = [
    "x",
    "y",
    "z",
    "waist_x",
    "waist_y",
    "z0_x",
    "z0_y",
    "wavelength",
    "index",
];

/// Finds the field of a Hermite-Gauss mode with measured inputs.
/// Use it when the real inputs have independent measurement uncertainties.
///
/// Same real inputs, in the same order, as [`hermite_gauss_amplitude`]; the orders `l` and `m`
/// stay plain. The result is `[re, im]`, each with its standard deviation. The value is the plain
/// result. A `near_limit` warning names an input that is within 2 standard deviations of the end
/// of its range.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// [`UncertainError::Plain`] for an input that the plain call refuses;
/// [`UncertainError::Unavailable`] when a part has no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::hermite_gauss_amplitude_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let w = Measured::new(1e-3_f64, 1e-5).unwrap();
/// let r = hermite_gauss_amplitude_u(0, 0, e(0.0), e(0.0), e(0.0), w, e(1e-6), e(1.0)).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`hermite_gauss_amplitude`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `hermite_gauss_amplitude`.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn hermite_gauss_amplitude_u<T: Float>(
    l: u32,
    m: u32,
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (v, s) = split([x, y, z, waist_radius, wavelength, index]);
    let plain = hermite_gauss_amplitude(
        l,
        m,
        x.value(),
        y.value(),
        z.value(),
        waist_radius.value(),
        wavelength.value(),
        index.value(),
    );
    plain.as_ref().map_err(|e| *e)?;
    let f = |a: &[f64; 6]| {
        hermite_gauss_amplitude::<f64>(l, m, a[0], a[1], a[2], a[3], a[4], a[5])
            .ok()
            .map(|(re, im)| [re, im])
    };
    pair(plain, std_devs(f, &HG, &v, &s)?)
}

/// Finds the intensity of a Hermite-Gauss mode with measured inputs.
/// Use it when the real inputs have independent measurement uncertainties.
///
/// Same real inputs, in the same order, as [`hermite_gauss_intensity`]; the orders `l` and `m`
/// stay plain. The value is the plain result.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// As [`hermite_gauss_amplitude_u`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::hermite_gauss_intensity_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let w = Measured::new(1e-3_f64, 1e-5).unwrap();
/// let r = hermite_gauss_intensity_u(0, 0, e(0.0), e(0.0), e(0.0), w, e(1e-6), e(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`hermite_gauss_intensity`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `hermite_gauss_intensity`.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn hermite_gauss_intensity_u<T: Float>(
    l: u32,
    m: u32,
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([x, y, z, waist_radius, wavelength, index]);
    let plain = hermite_gauss_intensity(
        l,
        m,
        x.value(),
        y.value(),
        z.value(),
        waist_radius.value(),
        wavelength.value(),
        index.value(),
    );
    plain.as_ref().map_err(|e| *e)?;
    let f = |a: &[f64; 6]| {
        hermite_gauss_intensity::<f64>(l, m, a[0], a[1], a[2], a[3], a[4], a[5])
            .ok()
            .map(|i| [i])
    };
    one(plain, std_devs(f, &HG, &v, &s)?)
}

/// Finds the field of a Laguerre-Gauss mode with measured inputs.
/// Use it when the real inputs have independent measurement uncertainties.
///
/// Same real inputs, in the same order, as [`laguerre_gauss_amplitude`]; the orders `p` and `l`
/// stay plain. The result is `[re, im]`, each with its standard deviation. The value is the plain
/// result.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// As [`hermite_gauss_amplitude_u`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::laguerre_gauss_amplitude_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let w = Measured::new(1e-3_f64, 1e-5).unwrap();
/// let r = laguerre_gauss_amplitude_u(0, 0, e(0.0), e(0.0), e(0.0), w, e(1e-6), e(1.0)).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`laguerre_gauss_amplitude`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `laguerre_gauss_amplitude`.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn laguerre_gauss_amplitude_u<T: Float>(
    p: u32,
    l: i32,
    r: Measured<T>,
    phi: Measured<T>,
    z: Measured<T>,
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (v, s) = split([r, phi, z, waist_radius, wavelength, index]);
    let plain = laguerre_gauss_amplitude(
        p,
        l,
        r.value(),
        phi.value(),
        z.value(),
        waist_radius.value(),
        wavelength.value(),
        index.value(),
    );
    plain.as_ref().map_err(|e| *e)?;
    let f = |a: &[f64; 6]| {
        laguerre_gauss_amplitude::<f64>(p, l, a[0], a[1], a[2], a[3], a[4], a[5])
            .ok()
            .map(|(re, im)| [re, im])
    };
    pair(plain, std_devs(f, &LG, &v, &s)?)
}

/// Finds the intensity of a Laguerre-Gauss mode with measured inputs.
/// Use it when the real inputs have independent measurement uncertainties.
///
/// Same real inputs, in the same order, as [`laguerre_gauss_intensity`]; the orders `p` and `l`
/// stay plain. The value is the plain result.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// As [`hermite_gauss_amplitude_u`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::laguerre_gauss_intensity_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let w = Measured::new(1e-3_f64, 1e-5).unwrap();
/// let r = laguerre_gauss_intensity_u(0, 0, e(0.0), e(0.0), e(0.0), w, e(1e-6), e(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`laguerre_gauss_intensity`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `laguerre_gauss_intensity`.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn laguerre_gauss_intensity_u<T: Float>(
    p: u32,
    l: i32,
    r: Measured<T>,
    phi: Measured<T>,
    z: Measured<T>,
    waist_radius: Measured<T>,
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([r, phi, z, waist_radius, wavelength, index]);
    let plain = laguerre_gauss_intensity(
        p,
        l,
        r.value(),
        phi.value(),
        z.value(),
        waist_radius.value(),
        wavelength.value(),
        index.value(),
    );
    plain.as_ref().map_err(|e| *e)?;
    let f = |a: &[f64; 6]| {
        laguerre_gauss_intensity::<f64>(p, l, a[0], a[1], a[2], a[3], a[4], a[5])
            .ok()
            .map(|i| [i])
    };
    one(plain, std_devs(f, &LG, &v, &s)?)
}

/// Finds the field of an elliptical Gaussian beam with measured inputs.
/// Use it when the real inputs have independent measurement uncertainties.
///
/// The nine real inputs of [`elliptical_gauss_amplitude`] come in groups, in the same order:
/// `position` is `[x, y, z]`, `waists` is `[waist_x, waist_y]`, `waist_places` is `[z0_x, z0_y]`.
/// The result is `[re, im]`, each with its standard deviation. The value is the plain result.
///
/// # Usage
/// Use the plain call when no input has an uncertainty.
///
/// # Errors
/// As [`hermite_gauss_amplitude_u`].
///
/// # Examples
/// ```
/// use ricemath_paraxial::modes::elliptical_gauss_amplitude_u;
/// use ricemath_paraxial::uncertain::Measured;
/// let e = Measured::exact;
/// let w = Measured::new(1e-3_f64, 1e-5).unwrap();
/// let r = elliptical_gauss_amplitude_u(
///     [e(0.0); 3], [w, e(2e-3)], [e(0.0); 2], e(1e-6), e(1.0),
/// ).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`elliptical_gauss_amplitude`] is the plain call, with no uncertainty.
///
/// # References
/// Same method and sources as `elliptical_gauss_amplitude`.
///
/// # Further reading
/// [Gaussian beam](https://en.wikipedia.org/wiki/Gaussian_beam) on English Wikipedia.
pub fn elliptical_gauss_amplitude_u<T: Float>(
    position: [Measured<T>; 3],
    waists: [Measured<T>; 2],
    waist_places: [Measured<T>; 2],
    wavelength: Measured<T>,
    index: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let all = [
        position[0],
        position[1],
        position[2],
        waists[0],
        waists[1],
        waist_places[0],
        waist_places[1],
        wavelength,
        index,
    ];
    let (v, s) = split(all);
    let t = all.map(|m| m.value());
    let plain = elliptical_gauss_amplitude(t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8]);
    plain.as_ref().map_err(|e| *e)?;
    let f = |a: &[f64; 9]| {
        elliptical_gauss_amplitude::<f64>(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8])
            .ok()
            .map(|(re, im)| [re, im])
    };
    pair(plain, std_devs(f, &EG, &v, &s)?)
}
