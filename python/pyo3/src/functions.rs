//! Every public function of the ctypes layer (`python/pyrmathparaxial/_native.py`), in f64 and f32
//! forms, grouped by source module. Each function has the same name and parameter names as in
//! the ctypes layer, releases the GIL around the math, and raises the same error classes.
use core::panic::AssertUnwindSafe;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyDictMethods, PyMemoryView, PyTuple};
use ricemath_paraxial::{CardinalPoints, Complex, Error, Image, Ray, RayMatrix, SeidelSums, Waist};

use crate::{PANIC, classes, detail_error, to_pyerr};

/// The largest number of elements of `system_matrix`, as `RM_PARAXIAL_MAX_ELEMENTS`.
const MAX_ELEMENTS: usize = 64;

/// A float type of the functions: f64 or f32. Python floats go through f64, as in ctypes.
pub(crate) trait Scalar: Copy + Send + 'static {
    /// The value of a Python float, rounded to this type as a C cast does.
    fn from_f64(value: f64) -> Self;
    /// The value as a Python float.
    fn to_f64(self) -> f64;
    /// The memoryview format of the type.
    const FORMAT: &'static str;
}

impl Scalar for f64 {
    fn from_f64(value: f64) -> Self {
        value
    }
    fn to_f64(self) -> f64 {
        self
    }
    const FORMAT: &'static str = "d";
}

impl Scalar for f32 {
    /// Rounds to the nearest f32, as a ctypes `c_float` does; the core crate's `Float` does it.
    fn from_f64(value: f64) -> Self {
        <f32 as ricemath_paraxial::Float>::from_f64(value)
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    const FORMAT: &'static str = "f";
}

/// A value read from a Python argument.
pub(crate) trait Input: Sized {
    /// Read the argument.
    fn input(value: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// A value returned to Python.
pub(crate) trait Output {
    /// Make the Python value.
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
}

impl Input for f64 {
    fn input(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<f64>()
    }
}

impl Input for f32 {
    fn input(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<f64>().map(f32::from_f64)
    }
}

impl Input for u32 {
    fn input(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<u32>()
    }
}

impl Input for i32 {
    fn input(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<i32>()
    }
}

impl Output for f64 {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(self.into_pyobject(py)?.into_any().unbind())
    }
}

impl Output for f32 {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.to_f64().output(py)
    }
}

impl<T: Scalar> Output for (T, T) {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok((self.0.to_f64(), self.1.to_f64())
            .into_pyobject(py)?
            .into_any()
            .unbind())
    }
}

/// The fields of a struct argument: the named attributes of a public type, or else the items
/// of a sequence, as `native(*value)` of ctypes reads them (missing items are 0).
fn values<const N: usize>(value: &Bound<'_, PyAny>, names: [&str; N]) -> PyResult<[f64; N]> {
    let mut out = [0.0; N];
    if names.iter().all(|name| value.hasattr(*name).unwrap_or(false)) {
        for (target, name) in out.iter_mut().zip(names) {
            *target = value.getattr(name)?.extract()?;
        }
        return Ok(out);
    }
    let items: Vec<Bound<'_, PyAny>> = value.try_iter()?.collect::<PyResult<_>>()?;
    if items.len() > N {
        return Err(PyTypeError::new_err("too many initializers"));
    }
    for (target, item) in out.iter_mut().zip(items) {
        *target = item.extract()?;
    }
    Ok(out)
}

/// An instance of a public type of the module, from its field values.
fn make(py: Python<'_>, class: &str, fields: &[f64]) -> PyResult<Py<PyAny>> {
    Ok(classes(py)?
        .getattr(class)?
        .call1(PyTuple::new(py, fields)?)?
        .unbind())
}

/// Input and output conversions of the public struct types.
macro_rules! structs {
    ($($ty:ident { $($field:ident),* })*) => {$(
        impl<T: Scalar> Input for $ty<T> {
            fn input(value: &Bound<'_, PyAny>) -> PyResult<Self> {
                let [$($field),*] = values(value, [$(stringify!($field)),*])?;
                Ok(Self { $($field: T::from_f64($field)),* })
            }
        }
        impl<T: Scalar> Output for $ty<T> {
            fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
                make(py, stringify!($ty), &[$(self.$field.to_f64()),*])
            }
        }
    )*};
}

structs! {
    RayMatrix { a, b, c, d }
    Ray { height, slope }
    Complex { re, im }
    Waist { radius, position }
    Image { distance, magnification }
    CardinalPoints {
        power, front_focal_point, back_focal_point, front_principal_point,
        back_principal_point, front_nodal_point, back_nodal_point
    }
    SeidelSums { spherical, coma, astigmatism, petzval, distortion }
}

/// Why a call has no result.
enum Failure {
    /// The core function returned an error.
    Core(Error),
    /// The core function panicked.
    Panic,
}

/// Run pure math with the GIL released; a panic becomes `Failure::Panic`, as in the C library.
fn run<R: Send>(py: Python<'_>, f: impl FnOnce() -> Result<R, Error> + Send) -> Result<R, Failure> {
    py.detach(|| match std::panic::catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(Failure::Core(error)),
        Err(_) => Err(Failure::Panic),
    })
}

/// The Python result of a call: the value, or the exception that the ctypes layer raises for the
/// C status of the same failure. `names` are the C argument names.
fn finish<R: Output>(py: Python<'_>, result: Result<R, Failure>, names: &[&str]) -> PyResult<Py<PyAny>> {
    match result {
        Ok(value) => value.output(py),
        Err(Failure::Core(error)) => Err(to_pyerr(py, &error, names)?),
        Err(Failure::Panic) => Err(detail_error(
            py,
            PANIC,
            "",
            "the library had an internal error",
            None,
            None,
        )?),
    }
}

/// The f64 and f32 functions of a table of core functions.
macro_rules! functions {
    ($($f64:ident, $f32:ident, $module:ident::$core:ident, ($($arg:ident),*);)*) => {
        $(
            functions!(@one $f64, f64, $module::$core, ($($arg),*));
            functions!(@one $f32, f32, $module::$core, ($($arg),*));
        )*
        /// Add the functions of the table to the module.
        fn add_table(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                module.add_function(wrap_pyfunction!($f64, module)?)?;
                module.add_function(wrap_pyfunction!($f32, module)?)?;
            )*
            Ok(())
        }
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, ($($arg:ident),*)) => {
        #[doc = concat!("Call ", stringify!($name), "; lengths share units; angles are radians.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),*))]
        fn $name(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $(let $arg = Input::input($arg)?;)*
            let result = run(py, move || ricemath_paraxial::$module::$core::<$t>($($arg),*));
            finish(py, result, &[$(stringify!($arg),)* "out"])
        }
    };
}

functions! {
    // matrix
    propagation, propagation_f32, matrix::propagation, (distance);
    thin_lens, thin_lens_f32, matrix::thin_lens, (focal_length);
    curved_mirror, curved_mirror_f32, matrix::curved_mirror, (curvature);
    curved_interface, curved_interface_f32, matrix::curved_interface, (curvature, index_before, index_after);
    compose, compose_f32, matrix::compose, (second, first);
    trace_ray, trace_ray_f32, matrix::trace_ray, (m, ray);
    determinant, determinant_f32, matrix::determinant, (m);
    grin_medium, grin_medium_f32, matrix::grin_medium, (length, gradient);
    real_refract, real_refract_f32, matrix::real_refract, (curvature, index_before, index_after, ray);
    real_transfer, real_transfer_f32, matrix::real_transfer, (distance, ray);
    // gaussian
    rayleigh_range, rayleigh_range_f32, gaussian::rayleigh_range, (waist_radius, wavelength, index);
    beam_radius, beam_radius_f32, gaussian::beam_radius, (waist_radius, rayleigh_range, z);
    wavefront_curvature, wavefront_curvature_f32, gaussian::wavefront_curvature, (rayleigh_range, z);
    gouy_phase, gouy_phase_f32, gaussian::gouy_phase, (rayleigh_range, z);
    divergence_half_angle, divergence_half_angle_f32, gaussian::divergence_half_angle, (waist_radius, wavelength, index);
    waist_from_beam, waist_from_beam_f32, gaussian::waist_from_beam, (beam_radius, curvature, wavelength, index);
    // beam
    transform_q, transform_q_f32, beam::transform_q, (m, q);
    waist_after_system, waist_after_system_f32, beam::waist_after_system, (m, waist, wavelength, index_in, index_out);
    mode_overlap, mode_overlap_f32, beam::mode_overlap, (q1, q2);
    mode_matching_distances, mode_matching_distances_f32, beam::mode_matching_distances, (waist_in, waist_out, focal_length, wavelength, index);
    // cavity
    g_parameter, g_parameter_f32, cavity::g_parameter, (length, curvature);
    cavity_waist, cavity_waist_f32, cavity::cavity_waist, (length, curvature_1, curvature_2, wavelength);
    gouy_phase_one_pass, gouy_phase_one_pass_f32, cavity::gouy_phase_one_pass, (length, curvature_1, curvature_2);
    round_trip_stability, round_trip_stability_f32, cavity::round_trip_stability, (m);
    round_trip_q, round_trip_q_f32, cavity::round_trip_q, (m);
    round_trip_gouy, round_trip_gouy_f32, cavity::round_trip_gouy, (m);
    mirror_spot_radii, mirror_spot_radii_f32, cavity::mirror_spot_radii, (length, curvature_1, curvature_2, wavelength);
    // lens
    thick_lens_matrix, thick_lens_matrix_f32, lens::thick_lens_matrix, (curvature_1, curvature_2, thickness, lens_index, medium_index);
    thick_lens_focal_length, thick_lens_focal_length_f32, lens::thick_lens_focal_length, (curvature_1, curvature_2, thickness, lens_index, medium_index);
    thin_lens_image, thin_lens_image_f32, lens::thin_lens_image, (focal_length, object_distance);
    abbe_number, abbe_number_f32, lens::abbe_number, (index_d, index_f, index_c);
    partial_dispersion, partial_dispersion_f32, lens::partial_dispersion, (index_short, index_long, index_f, index_c);
    axial_colour, axial_colour_f32, lens::axial_colour, (focal_length, abbe);
    secondary_spectrum, secondary_spectrum_f32, lens::secondary_spectrum, (focal_length, partial_1, abbe_1, partial_2, abbe_2);
    // cardinal
    cardinal_points, cardinal_points_f32, cardinal::cardinal_points, (m, index_in, index_out);
    system_image, system_image_f32, cardinal::system_image, (m, object_distance);
    matrix_from_cardinal, matrix_from_cardinal_f32, cardinal::matrix_from_cardinal, (power, front_principal_point, back_principal_point, index_in, index_out);
    // seidel
    surface_seidel, surface_seidel_f32, seidel::surface_seidel, (curvature, index_before, index_after, marginal, chief);
    stop_shift_seidel, stop_shift_seidel_f32, seidel::stop_shift_seidel, (sums, e);
    thin_lens_seidel, thin_lens_seidel_f32, seidel::thin_lens_seidel, (power, lens_index, shape, position, height, lagrange);
    best_form_shape, best_form_shape_f32, seidel::best_form_shape, (lens_index, position);
}

/// The mode functions return `Complex` for an amplitude, as the ctypes layer does; the core
/// functions return a pair.
mod modes {
    use ricemath_paraxial::{Complex, Error, Float, modes};

    /// `hermite_gauss_amplitude` with a `Complex` result.
    pub(super) fn hermite_gauss_amplitude<T: Float>(l: u32, m: u32, x: T, y: T, z: T, w: T, wl: T, n: T) -> Result<Complex<T>, Error> {
        modes::hermite_gauss_amplitude(l, m, x, y, z, w, wl, n).map(|(re, im)| Complex { re, im })
    }
    /// `hermite_gauss_intensity`, as the core function.
    pub(super) fn hermite_gauss_intensity<T: Float>(l: u32, m: u32, x: T, y: T, z: T, w: T, wl: T, n: T) -> Result<T, Error> {
        modes::hermite_gauss_intensity(l, m, x, y, z, w, wl, n)
    }
    /// `laguerre_gauss_intensity`, as the core function.
    pub(super) fn laguerre_gauss_intensity<T: Float>(p: u32, l: i32, r: T, phi: T, z: T, w: T, wl: T, n: T) -> Result<T, Error> {
        modes::laguerre_gauss_intensity(p, l, r, phi, z, w, wl, n)
    }
    /// `laguerre_gauss_amplitude` with a `Complex` result.
    pub(super) fn laguerre_gauss_amplitude<T: Float>(p: u32, l: i32, r: T, phi: T, z: T, w: T, wl: T, n: T) -> Result<Complex<T>, Error> {
        modes::laguerre_gauss_amplitude(p, l, r, phi, z, w, wl, n).map(|(re, im)| Complex { re, im })
    }
    /// `elliptical_gauss_amplitude` with a `Complex` result.
    pub(super) fn elliptical_gauss_amplitude<T: Float>(a: [T; 9]) -> Result<Complex<T>, Error> {
        modes::elliptical_gauss_amplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]).map(|(re, im)| Complex { re, im })
    }
}

/// The f64 and f32 mode functions: `name, name_f32, local_function, (arguments)`.
macro_rules! mode_functions {
    ($($(#[$attr:meta])* $f64:ident, $f32:ident, $core:ident, ($($arg:ident),*);)*) => {
        $(
            mode_functions!(@one [$(#[$attr])*] $f64, f64, $core, ($($arg),*));
            mode_functions!(@one [$(#[$attr])*] $f32, f32, $core, ($($arg),*));
        )*
        /// Add the mode functions to the module.
        fn add_modes(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                module.add_function(wrap_pyfunction!($f64, module)?)?;
                module.add_function(wrap_pyfunction!($f32, module)?)?;
            )*
            module.add_function(wrap_pyfunction!(elliptical_gauss_amplitude, module)?)?;
            module.add_function(wrap_pyfunction!(elliptical_gauss_amplitude_f32, module)?)?;
            Ok(())
        }
    };
    (@one [$(#[$attr:meta])*] $name:ident, $t:ty, $core:ident, ($first:ident $(, $arg:ident)*)) => {
        #[doc = concat!("Call ", stringify!($name), "; lengths share units; angles are radians.")]
        #[pyfunction]
        #[pyo3(signature = ($first $(, $arg)*))]
        $(#[$attr])*
        fn $name($first: &Bound<'_, PyAny> $(, $arg: &Bound<'_, PyAny>)*) -> PyResult<Py<PyAny>> {
            let py = $first.py();
            let $first = Input::input($first)?;
            $(let $arg = Input::input($arg)?;)*
            let result = run(py, move || modes::$core::<$t>($first $(, $arg)*));
            finish(py, result, &[stringify!($first), $(stringify!($arg),)* "out"])
        }
    };
}

mode_functions! {
    hermite_gauss_amplitude, hermite_gauss_amplitude_f32, hermite_gauss_amplitude, (l, m, x, y, z, waist_radius, wavelength, index);
    hermite_gauss_intensity, hermite_gauss_intensity_f32, hermite_gauss_intensity, (l, m, x, y, z, waist_radius, wavelength, index);
    laguerre_gauss_amplitude, laguerre_gauss_amplitude_f32, laguerre_gauss_amplitude, (p, l, r, phi, z, waist_radius, wavelength, index);
    laguerre_gauss_intensity, laguerre_gauss_intensity_f32, laguerre_gauss_intensity, (p, l, r, phi, z, waist_radius, wavelength, index);
}

/// The names of the nine arguments of `elliptical_gauss_amplitude`.
const ELLIPTICAL_NAMES: [&str; 9] = ["x", "y", "z", "waist_x", "waist_y", "z0_x", "z0_y", "wavelength", "index"];

/// Bind the nine arguments of `elliptical_gauss_amplitude` by position or by name, as Python does.
fn bind_elliptical<'py>(args: &Bound<'py, PyTuple>, kwargs: Option<&Bound<'py, PyDict>>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let name = "elliptical_gauss_amplitude";
    if args.len() > ELLIPTICAL_NAMES.len() {
        return Err(PyTypeError::new_err(format!("{name}() takes {} positional arguments but {} were given", ELLIPTICAL_NAMES.len(), args.len())));
    }
    let mut bound = Vec::with_capacity(ELLIPTICAL_NAMES.len());
    for (i, key) in ELLIPTICAL_NAMES.iter().enumerate() {
        let named = match kwargs {
            Some(k) => k.get_item(key)?,
            None => None,
        };
        match (args.get_item(i).ok(), named) {
            (Some(_), Some(_)) => return Err(PyTypeError::new_err(format!("{name}() got multiple values for argument '{key}'"))),
            (Some(v), None) | (None, Some(v)) => bound.push(v),
            (None, None) => return Err(PyTypeError::new_err(format!("{name}() missing required argument: '{key}'"))),
        }
    }
    if let Some(k) = kwargs {
        for key in k.keys() {
            let key: String = key.extract()?;
            if !ELLIPTICAL_NAMES.contains(&key.as_str()) {
                return Err(PyTypeError::new_err(format!("{name}() got an unexpected keyword argument '{key}'")));
            }
        }
    }
    Ok(bound)
}

/// The f64 and f32 forms of `elliptical_gauss_amplitude`, which has nine arguments.
macro_rules! elliptical_function {
    ($name:ident, $t:ty) => {
        #[doc = concat!("Call ", stringify!($name), "; lengths share units.")]
        #[pyfunction]
        #[pyo3(signature = (*args, **kwargs), text_signature = "(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)")]
        fn $name(py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
            let bound = bind_elliptical(args, kwargs)?;
            let list = bound.iter().map(Input::input).collect::<PyResult<Vec<$t>>>()?;
            let values: [$t; 9] = list.try_into().map_err(|_| PyTypeError::new_err("nine numbers are needed"))?;
            let result = run(py, move || modes::elliptical_gauss_amplitude::<$t>(values));
            let mut names = ELLIPTICAL_NAMES.to_vec();
            names.push("out");
            finish(py, result, &names)
        }
    };
}
elliptical_function!(elliptical_gauss_amplitude, f64);
elliptical_function!(elliptical_gauss_amplitude_f32, f32);

/// The elements of `system_matrix`: a C-contiguous buffer of the float type (or of bytes), four
/// values per matrix, through the buffer protocol; or else a sequence of ray matrices. The
/// errors are the errors of `_functions.py` for the same input.
fn elements<T: Scalar>(value: &Bound<'_, PyAny>) -> PyResult<Vec<RayMatrix<T>>> {
    let Ok(view) = PyMemoryView::from(value) else {
        return value
            .try_iter()?
            .map(|item| RayMatrix::<T>::input(&item?))
            .collect();
    };
    let format: String = view.getattr("format")?.extract()?;
    if !view.getattr("c_contiguous")?.extract::<bool>()? {
        return Err(PyTypeError::new_err(
            "elements: the buffer must be C-contiguous",
        ));
    }
    if format != T::FORMAT && format != "B" {
        return Err(PyTypeError::new_err(format!(
            "elements: the buffer item type must be '{}' or 'B', not {format:?}",
            T::FORMAT
        )));
    }
    let bytes = view.call_method0("tobytes")?;
    let bytes: &[u8] = bytes.cast::<PyBytes>()?.as_bytes();
    let size = size_of::<T>();
    if bytes.len() % (4 * size) != 0 {
        return Err(PyValueError::new_err(
            "elements: the buffer size must be a multiple of four items",
        ));
    }
    let floats: Vec<f64> = bytes
        .chunks_exact(size)
        .map(|chunk| {
            if size == 8 {
                chunk.try_into().map_or(f64::NAN, f64::from_ne_bytes)
            } else {
                chunk
                    .try_into()
                    .map_or(f64::NAN, |b| f64::from(f32::from_ne_bytes(b)))
            }
        })
        .collect();
    Ok(floats
        .chunks_exact(4)
        .filter_map(|m| match m {
            [a, b, c, d] => Some(RayMatrix {
                a: T::from_f64(*a),
                b: T::from_f64(*b),
                c: T::from_f64(*c),
                d: T::from_f64(*d),
            }),
            _ => None,
        })
        .collect())
}

/// `system_matrix` of either float type, with the length cap of the C library.
fn system<T: Scalar + ricemath_paraxial::Float>(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let list = elements::<T>(value)?;
    if list.len() > MAX_ELEMENTS {
        return Err(detail_error(
            py,
            crate::INVALID_INPUT + 512,
            "elements_len",
            "must not be greater than 64",
            Some(64),
            u64::try_from(list.len()).ok(),
        )?);
    }
    let result = run(py, move || ricemath_paraxial::matrix::system_matrix(&list));
    finish(py, result, &["elements", "elements_len", "out"])
}

/// Compose up to 64 elements; B is a length and C an inverse length.
#[pyfunction]
#[pyo3(signature = (elements))]
fn system_matrix(py: Python<'_>, elements: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    system::<f64>(py, elements)
}

/// Compose up to 64 elements in f32; B is a length and C an inverse length.
#[pyfunction]
#[pyo3(signature = (elements))]
fn system_matrix_f32(py: Python<'_>, elements: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    system::<f32>(py, elements)
}

/// Add every public function and the public types to the module.
///
/// # Errors
/// A Python error when a function or type cannot be added.
pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_table(module)?;
    add_modes(module)?;
    module.add_function(wrap_pyfunction!(system_matrix, module)?)?;
    module.add_function(wrap_pyfunction!(system_matrix_f32, module)?)?;
    let classes = classes(module.py())?;
    for name in [
        "RayMatrix",
        "Ray",
        "Complex",
        "Waist",
        "Image",
        "CardinalPoints",
        "SeidelSums",
    ] {
        module.add(name, classes.getattr(name)?)?;
    }
    module.add("__version__", ricemath_paraxial::VERSION)?;
    Ok(())
}
