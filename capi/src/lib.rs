//! Stateless C interface. Value outputs are written only on success; details are caller-owned.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
pub mod number_forms;
mod ratio;
pub use ratio::RmRatio;
use ratio::{boundary, narrow, pointer, validate};
mod uncertain;
pub mod uncertain_f32;
pub mod uncertain_f64;
use ricemath_paraxial::{
    CardinalPoints, Complex, Error, Float, Image, Ray, RayMatrix, SeidelSums, Waist,
};
pub use uncertain::rm_paraxial_note_text;
#[cfg(all(not(feature = "std"), not(test)))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // A no_std static library must supply its panic handler; use panic=abort.
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_PARAXIAL_OK: i32 = 0;
/// An `Error::InvalidInput`.
pub const RM_PARAXIAL_INVALID_INPUT: i32 = 1;
/// An `Error::NoValue`.
pub const RM_PARAXIAL_NO_VALUE: i32 = 2;
/// A null pointer argument.
pub const RM_PARAXIAL_NULL_POINTER: i32 = 3;
/// A caught panic.
pub const RM_PARAXIAL_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_PARAXIAL_UNKNOWN_ERROR: i32 = 5;
/// Maximum number of matrix elements in one system call.
pub const RM_PARAXIAL_MAX_ELEMENTS: usize = 64;
macro_rules! structure {
    ($c:ident, $rust:ident, $doc:literal, $($field:ident: $desc:literal),+) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $c<T> { $(#[doc = $desc] pub $field: T),+ }
        impl<T> From<$rust<T>> for $c<T> {
            fn from(value: $rust<T>) -> Self { Self { $($field: value.$field),+ } }
        }
        impl<T> From<$c<T>> for $rust<T> {
            fn from(value: $c<T>) -> Self { Self { $($field: value.$field),+ } }
        }
    };
}
structure!(RmParaxialRayMatrix, RayMatrix, "C ray transfer matrix.", a: "Height per height.", b: "Height per slope (length).", c: "Slope per height (inverse length).", d: "Slope per slope.");
structure!(RmParaxialRay, Ray, "C paraxial ray.", height: "Height (length).", slope: "Slope in the medium (dimensionless).");
structure!(RmParaxialComplex, Complex, "C complex number.", re: "Real component.", im: "Imaginary component.");
structure!(RmParaxialWaist, Waist, "C beam waist.", radius: "Waist radius (length).", position: "Signed position relative to the reference plane (length).");
structure!(RmParaxialImage, Image, "C lens image.", distance: "Image distance (length), negative for a virtual image.", magnification: "Transverse magnification (dimensionless).");
structure!(RmParaxialCardinalPoints, CardinalPoints, "C cardinal points, positive along light travel from the input or output plane.", power: "Power (inverse length).", front_focal_point: "Front focal point from the input plane (length).", back_focal_point: "Back focal point from the output plane (length).", front_principal_point: "Front principal point from the input plane (length).", back_principal_point: "Back principal point from the output plane (length).", front_nodal_point: "Front nodal point from the input plane (length).", back_nodal_point: "Back nodal point from the output plane (length).");
structure!(RmParaxialSeidelSums, SeidelSums, "C surface Seidel sums, each in length units.", spherical: "Spherical aberration.", coma: "Coma.", astigmatism: "Astigmatism.", petzval: "Petzval curvature of field.", distortion: "Distortion.");
fn positioned(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    let position = inputs.iter().position(|input| *input == name);
    position
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|k| k.checked_mul(256)?.checked_add(kind))
        .unwrap_or(kind)
}
/// Encode the error kind and the one-based argument position, when its name is known.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => positioned(RM_PARAXIAL_INVALID_INPUT, name, inputs),
        Error::NoValue { .. } => RM_PARAXIAL_NO_VALUE,
        _ => RM_PARAXIAL_UNKNOWN_ERROR,
    }
}
/// Optional numeric detail: expected integer.
pub const RM_PARAXIAL_DETAIL_EXPECTED: u32 = 1;
/// Optional numeric detail: found integer.
pub const RM_PARAXIAL_DETAIL_FOUND: u32 = 2;
/// Optional numeric detail: index.
pub const RM_PARAXIAL_DETAIL_INDEX: u32 = 4;
/// Optional numeric detail: expected floating value.
pub const RM_PARAXIAL_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Optional numeric detail: found floating value.
pub const RM_PARAXIAL_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned details shared by f64 and f32 functions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmParaxialErrorDetail {
    /// Status code, including the C argument position.
    pub code: i32,
    /// Bits identifying valid numeric fields; other numbers are zero.
    pub set: u32,
    /// Expected integer, if its bit is set.
    pub expected: u64,
    /// Found integer, if its bit is set.
    pub found: u64,
    /// Index, if its bit is set.
    pub index: u64,
    /// Expected floating value, if its bit is set.
    pub expected_value: f64,
    /// Found floating value, if its bit is set.
    pub found_value: f64,
    /// Core field name as NUL-terminated UTF-8.
    pub field: [c_char; 32],
    /// Explanation as NUL-terminated UTF-8.
    pub reason: [c_char; 128],
}
fn zero_detail() -> RmParaxialErrorDetail {
    RmParaxialErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
/// Small internal fault representation; details are materialized at the C boundary.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}
impl Fault {
    /// Build a fault from a code, a field name and a reason; the bindings use it for measured calls.
    #[must_use]
    pub fn new(code: i32, field: &'static str, reason: &'static str) -> Self {
        Self {
            code,
            field,
            reason,
            expected: None,
            found: None,
        }
    }
    /// Build zero-padded caller details without allocation.
    #[must_use]
    pub fn detail(&self) -> RmParaxialErrorDetail {
        let mut detail = zero_detail();
        detail.code = self.code;
        if let Some(value) = self.expected {
            detail.expected = value;
            detail.set |= RM_PARAXIAL_DETAIL_EXPECTED;
        }
        if let Some(value) = self.found {
            detail.found = value;
            detail.set |= RM_PARAXIAL_DETAIL_FOUND;
        }
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}
fn copy_text(output: &mut [c_char], text: &str) {
    let mut end = text.len().min(output.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (target, byte) in output.iter_mut().zip(text.bytes().take(end)) {
        *target = c_char::from_ne_bytes([byte]);
    }
}
/// Preserve the core field name and reason alongside the existing C status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault::new(error_code(e, inputs), field, reason)
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmParaxialErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_PARAXIAL_OK, zero_detail()),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the C caller guarantees a disjoint, aligned, writable detail struct.
        unsafe { detail.write(value) };
    }
    code
}
type Call<T> = Result<T, Error>;
unsafe fn invoke<R, C: From<R>>(
    p: *mut C,
    n: &[&str],
    f: impl FnOnce() -> Call<R>,
) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault::new(
            RM_PARAXIAL_PANIC,
            "",
            "the library had an internal error",
        ));
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: the caller provides a valid writable output; inputs have already been read.
            unsafe { p.write(value.into()) };
            Ok(())
        }
        Err(e) => Err(fault_of(&e, n)),
    }
}
macro_rules! c_type {
    (T, $t:ty) => { $t };
    (RayMatrix, $t:ty) => { RmParaxialRayMatrix<$t> };
    (Ray, $t:ty) => { RmParaxialRay<$t> };
    (Complex, $t:ty) => { RmParaxialComplex<$t> };
    (Waist, $t:ty) => { RmParaxialWaist<$t> };
    (Image, $t:ty) => { RmParaxialImage<$t> };
    (CardinalPoints, $t:ty) => { RmParaxialCardinalPoints<$t> };
    (SeidelSums, $t:ty) => { RmParaxialSeidelSums<$t> };
}
macro_rules! input_type {
    (u32, $t:ty) => { u32 };
    (i32, $t:ty) => { i32 };
    (T, $t:ty) => { $t };
    ($kind:ident, $t:ty) => { *const c_type!($kind, $t) };
}
macro_rules! check_pointer {
    (u32, $arg:ident, $names:ident) => {};
    (i32, $arg:ident, $names:ident) => {};
    (T, $arg:ident, $names:ident) => {};
    ($kind:ident, $arg:ident, $names:ident) => {
        if $arg.is_null() {
            return Err(Fault::new(
                positioned(RM_PARAXIAL_NULL_POINTER, stringify!($arg), $names),
                stringify!($arg),
                "the pointer is null",
            ));
        }
    };
}
macro_rules! read_input {
    (u32, $arg:ident) => {
        $arg
    };
    (i32, $arg:ident) => {
        $arg
    };
    (T, $arg:ident) => {
        $arg
    };
    ($kind:ident, $arg:ident) => {{
        // SAFETY: null checks passed; the caller guarantees a valid aligned readable struct.
        unsafe { $arg.read() }.into()
    }};
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, $module:ident::$core:ident, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        export!(@one $doc, $f64, f64, $module::$core, ($($arg: $kind),*) -> $out);
        export!(@one $doc, $f32, f32, $module::$core, ($($arg: $kind),*) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $module:ident::$core:ident, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their declared types. Input structs
        /// must be initialized and readable; `out` must be writable. Inputs may overlap `out`.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. The library does not check overlap. A thread or task
        /// uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: input_type!($kind, $t),)* out: *mut c_type!($out, $t), detail: *mut RmParaxialErrorDetail) -> i32 {
            let names = &[$(stringify!($arg),)* "out"];
            let result = (|| {
                $(check_pointer!($kind, $arg, names);)*
                check_pointer!(Output, out, names);
                $(let $arg = read_input!($kind, $arg);)*
                // SAFETY: output was checked and is writable by the caller's contract.
                unsafe { invoke(out, names, || ricemath_paraxial::$module::$core($($arg),*)) }
            })();
            // SAFETY: the caller guarantees a valid disjoint detail struct, or null.
            unsafe { finish(result, detail) }
        }
    };
}
export!("Free propagation by a distance in length units.", rm_paraxial_propagation, rm_paraxial_propagation_f32, matrix::propagation, (distance: T) -> RayMatrix);
export!("Thin lens with focal length in length units.", rm_paraxial_thin_lens, rm_paraxial_thin_lens_f32, matrix::thin_lens, (focal_length: T) -> RayMatrix);
export!("Curved mirror with curvature in inverse length units.", rm_paraxial_curved_mirror, rm_paraxial_curved_mirror_f32, matrix::curved_mirror, (curvature: T) -> RayMatrix);
export!("Refracting interface with inverse length curvature and dimensionless indices.", rm_paraxial_curved_interface, rm_paraxial_curved_interface_f32, matrix::curved_interface, (curvature: T, index_before: T, index_after: T) -> RayMatrix);
export!("Compose matrices with B in length units and C in inverse length units.", rm_paraxial_compose, rm_paraxial_compose_f32, matrix::compose, (second: RayMatrix, first: RayMatrix) -> RayMatrix);
export!("Trace a ray with height in length units and dimensionless slope.", rm_paraxial_trace_ray, rm_paraxial_trace_ray_f32, matrix::trace_ray, (m: RayMatrix, ray: Ray) -> Ray);
export!("Dimensionless determinant of a ray matrix.", rm_paraxial_determinant, rm_paraxial_determinant_f32, matrix::determinant, (m: RayMatrix) -> T);
export!("Rayleigh range in the same unit as the input lengths; index is dimensionless.", rm_paraxial_rayleigh_range, rm_paraxial_rayleigh_range_f32, gaussian::rayleigh_range, (waist_radius: T, wavelength: T, index: T) -> T);
export!("Intensity radius in the same unit as the input lengths.", rm_paraxial_beam_radius, rm_paraxial_beam_radius_f32, gaussian::beam_radius, (waist_radius: T, rayleigh_range: T, z: T) -> T);
export!("Wavefront curvature in inverse input length units.", rm_paraxial_wavefront_curvature, rm_paraxial_wavefront_curvature_f32, gaussian::wavefront_curvature, (rayleigh_range: T, z: T) -> T);
export!("Gouy phase in radians; inputs share one length unit.", rm_paraxial_gouy_phase, rm_paraxial_gouy_phase_f32, gaussian::gouy_phase, (rayleigh_range: T, z: T) -> T);
export!("Far-field half-angle in radians; lengths share one unit and index is dimensionless.", rm_paraxial_divergence_half_angle, rm_paraxial_divergence_half_angle_f32, gaussian::divergence_half_angle, (waist_radius: T, wavelength: T, index: T) -> T);
export!("Waist radius and signed position in input length units; curvature is inverse length.", rm_paraxial_waist_from_beam, rm_paraxial_waist_from_beam_f32, gaussian::waist_from_beam, (beam_radius: T, curvature: T, wavelength: T, index: T) -> Waist);
export!("Transform q in length units; matrix B is length and C inverse length.", rm_paraxial_transform_q, rm_paraxial_transform_q_f32, beam::transform_q, (m: RayMatrix, q: Complex) -> Complex);
export!("Output waist in input length units, relative to the output plane; indices are dimensionless.", rm_paraxial_waist_after_system, rm_paraxial_waist_after_system_f32, beam::waist_after_system, (m: RayMatrix, waist: Waist, wavelength: T, index_in: T, index_out: T) -> Waist);
export!("Dimensionless cavity g; length and inverse length curvature use one unit.", rm_paraxial_g_parameter, rm_paraxial_g_parameter_f32, cavity::g_parameter, (length: T, curvature: T) -> T);
export!("Cavity waist radius and position from mirror 1 in input length units, for index 1.", rm_paraxial_cavity_waist, rm_paraxial_cavity_waist_f32, cavity::cavity_waist, (length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Waist);
export!("One-pass cavity Gouy phase in radians; curvatures are inverse length.", rm_paraxial_gouy_phase_one_pass, rm_paraxial_gouy_phase_one_pass_f32, cavity::gouy_phase_one_pass, (length: T, curvature_1: T, curvature_2: T) -> T);
export!("Thick lens matrix; curvatures are inverse length, thickness length, indices dimensionless.", rm_paraxial_thick_lens_matrix, rm_paraxial_thick_lens_matrix_f32, lens::thick_lens_matrix, (curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> RayMatrix);
export!("Effective focal length in input length units; curvatures are inverse length, indices dimensionless.", rm_paraxial_thick_lens_focal_length, rm_paraxial_thick_lens_focal_length_f32, lens::thick_lens_focal_length, (curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> T);
export!("Image distance in input length units and dimensionless magnification.", rm_paraxial_thin_lens_image, rm_paraxial_thin_lens_image_f32, lens::thin_lens_image, (focal_length: T, object_distance: T) -> Image);
export!("Cardinal points in matrix length units and inverse length power; indices dimensionless.", rm_paraxial_cardinal_points, rm_paraxial_cardinal_points_f32, cardinal::cardinal_points, (m: RayMatrix, index_in: T, index_out: T) -> CardinalPoints);
export!("Seidel sums in length units; curvature inverse length, indices and ray slopes dimensionless.", rm_paraxial_surface_seidel, rm_paraxial_surface_seidel_f32, seidel::surface_seidel, (curvature: T, index_before: T, index_after: T, marginal: Ray, chief: Ray) -> SeidelSums);
export!("Graded-index medium matrix; length in length units, gradient in inverse squared length.", rm_paraxial_grin_medium, rm_paraxial_grin_medium_f32, matrix::grin_medium, (length: T, gradient: T) -> RayMatrix);
export!("Refracted real ray; curvature inverse length, indices dimensionless, height in length units.", rm_paraxial_real_refract, rm_paraxial_real_refract_f32, matrix::real_refract, (curvature: T, index_before: T, index_after: T, ray: Ray) -> Ray);
export!("Real ray after a straight path of the given length.", rm_paraxial_real_transfer, rm_paraxial_real_transfer_f32, matrix::real_transfer, (distance: T, ray: Ray) -> Ray);
export!("Dimensionless Abbe number from the indices at the d, F and C lines.", rm_paraxial_abbe_number, rm_paraxial_abbe_number_f32, lens::abbe_number, (index_d: T, index_f: T, index_c: T) -> T);
export!("Dimensionless relative partial dispersion; all four indices are dimensionless.", rm_paraxial_partial_dispersion, rm_paraxial_partial_dispersion_f32, lens::partial_dispersion, (index_short: T, index_long: T, index_f: T, index_c: T) -> T);
export!("Axial colour in the unit of the focal length; the Abbe number is dimensionless.", rm_paraxial_axial_colour, rm_paraxial_axial_colour_f32, lens::axial_colour, (focal_length: T, abbe: T) -> T);
export!("Secondary spectrum in the unit of the focal length; partials and Abbe numbers are dimensionless.", rm_paraxial_secondary_spectrum, rm_paraxial_secondary_spectrum_f32, lens::secondary_spectrum, (focal_length: T, partial_1: T, abbe_1: T, partial_2: T, abbe_2: T) -> T);
export!("Stop-shifted Seidel sums; e is dimensionless.", rm_paraxial_stop_shift_seidel, rm_paraxial_stop_shift_seidel_f32, seidel::stop_shift_seidel, (sums: SeidelSums, e: T) -> SeidelSums);
export!("Seidel sums of a thin lens; power inverse length, height and position in length units.", rm_paraxial_thin_lens_seidel, rm_paraxial_thin_lens_seidel_f32, seidel::thin_lens_seidel, (power: T, lens_index: T, shape: T, position: T, height: T, lagrange: T) -> SeidelSums);
export!("Dimensionless shape factor that makes spherical aberration stationary.", rm_paraxial_best_form_shape, rm_paraxial_best_form_shape_f32, seidel::best_form_shape, (lens_index: T, position: T) -> T);
export!("Power coupling of coaxial beams; q uses common length units.", rm_paraxial_mode_overlap, rm_paraxial_mode_overlap_f32, beam::mode_overlap, (q1: Complex, q2: Complex) -> T);
export!("System image distance and magnification in matrix length units.", rm_paraxial_system_image, rm_paraxial_system_image_f32, cardinal::system_image, (m: RayMatrix, object_distance: T) -> Image);
export!("Matrix from inverse length power, principal points and dimensionless indices.", rm_paraxial_matrix_from_cardinal, rm_paraxial_matrix_from_cardinal_f32, cardinal::matrix_from_cardinal, (power: T, front_principal_point: T, back_principal_point: T, index_in: T, index_out: T) -> RayMatrix);
export!("Dimensionless stable round-trip half trace; determinant one required.", rm_paraxial_round_trip_stability, rm_paraxial_round_trip_stability_f32, cavity::round_trip_stability, (m: RayMatrix) -> T);
export!("Stable round-trip q in matrix length units; determinant one required.", rm_paraxial_round_trip_q, rm_paraxial_round_trip_q_f32, cavity::round_trip_q, (m: RayMatrix) -> Complex);
export!("Round-trip Gouy phase in radians; determinant one required.", rm_paraxial_round_trip_gouy, rm_paraxial_round_trip_gouy_f32, cavity::round_trip_gouy, (m: RayMatrix) -> T);
export!("M-squared Rayleigh range in input length units; index and m2 are dimensionless.", rm_paraxial_rayleigh_range_m2, rm_paraxial_rayleigh_range_m2_f32, gaussian::rayleigh_range_m2, (waist_radius: T, wavelength: T, index: T, m2: T) -> T);
export!("M-squared far-field half-angle in radians; input lengths share one unit.", rm_paraxial_divergence_half_angle_m2, rm_paraxial_divergence_half_angle_m2_f32, gaussian::divergence_half_angle_m2, (waist_radius: T, wavelength: T, index: T, m2: T) -> T);
export!("Hermite-Gauss Gouy phase in radians; lengths share one unit and orders are unsigned.", rm_paraxial_gouy_phase_hermite_gauss, rm_paraxial_gouy_phase_hermite_gauss_f32, gaussian::gouy_phase_hermite_gauss, (rayleigh_range: T, z: T, m: u32, n: u32) -> T);
export!("Laguerre-Gauss Gouy phase in radians; p is unsigned and l is signed.", rm_paraxial_gouy_phase_laguerre_gauss, rm_paraxial_gouy_phase_laguerre_gauss_f32, gaussian::gouy_phase_laguerre_gauss, (rayleigh_range: T, z: T, p: u32, l: i32) -> T);
export!("Repeated matrix product; B uses length units and C inverse length units.", rm_paraxial_matrix_power, rm_paraxial_matrix_power_f32, matrix::matrix_power, (m: RayMatrix, n: u32) -> RayMatrix);
export!("Hermite-Gauss field as real and imaginary parts, unit 1/length; lengths share one unit, orders unsigned.", rm_paraxial_hermite_gauss_amplitude, rm_paraxial_hermite_gauss_amplitude_f32, modes::hermite_gauss_amplitude, (l: u32, m: u32, x: T, y: T, z: T, waist_radius: T, wavelength: T, index: T) -> Complex);
export!("Hermite-Gauss intensity, unit 1/length squared; lengths share one unit, orders unsigned.", rm_paraxial_hermite_gauss_intensity, rm_paraxial_hermite_gauss_intensity_f32, modes::hermite_gauss_intensity, (l: u32, m: u32, x: T, y: T, z: T, waist_radius: T, wavelength: T, index: T) -> T);
export!("Laguerre-Gauss field as real and imaginary parts, unit 1/length; p unsigned, l signed, r at least 0, phi in radians.", rm_paraxial_laguerre_gauss_amplitude, rm_paraxial_laguerre_gauss_amplitude_f32, modes::laguerre_gauss_amplitude, (p: u32, l: i32, r: T, phi: T, z: T, waist_radius: T, wavelength: T, index: T) -> Complex);
export!("Laguerre-Gauss intensity, unit 1/length squared; p unsigned, l signed, r at least 0, phi in radians.", rm_paraxial_laguerre_gauss_intensity, rm_paraxial_laguerre_gauss_intensity_f32, modes::laguerre_gauss_intensity, (p: u32, l: i32, r: T, phi: T, z: T, waist_radius: T, wavelength: T, index: T) -> T);
export!("Elliptical Gauss field as real and imaginary parts, unit 1/length; lengths share one unit.", rm_paraxial_elliptical_gauss_amplitude, rm_paraxial_elliptical_gauss_amplitude_f32, modes::elliptical_gauss_amplitude, (x: T, y: T, z: T, waist_x: T, waist_y: T, z0_x: T, z0_y: T, wavelength: T, index: T) -> Complex);
impl<T> From<(T, T)> for RmParaxialComplex<T> {
    fn from(value: (T, T)) -> Self {
        Self {
            re: value.0,
            im: value.1,
        }
    }
}
macro_rules! export_spots {
    ($name:ident, $t:ty) => {
        export_spots!($name, $t, cavity::mirror_spot_radii, (length, curvature_1, curvature_2, wavelength), (out_mirror_1, out_mirror_2));
    };
    ($name:ident, $t:ty, $module:ident::$core:ident, ($($arg:ident),+), ($first:ident, $second:ident)) => {
        /// Two scalar results in the units defined by the corresponding core function.
        ///
        /// # Safety
        /// Each output must be non-null, aligned and writable for one scalar.
        /// Outputs may overlap; the second is written last. `detail` is null or aligned,
        /// writable for one detail struct, and disjoint from both outputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($arg: $t,)+
            $first: *mut $t,
            $second: *mut $t,
            detail: *mut RmParaxialErrorDetail,
        ) -> i32 {
            let names = &[$(stringify!($arg),)+ stringify!($first), stringify!($second)];
            let result = (|| {
                check_pointer!(Output, $first, names);
                check_pointer!(Output, $second, names);
                let mut pair = (0.0, 0.0);
                // SAFETY: pair is a live aligned writable local, disjoint from all inputs.
                unsafe {
                    invoke(&raw mut pair, names, || {
                        ricemath_paraxial::$module::$core($($arg),+)
                    })
                }?;
                // SAFETY: both pointers passed null checks and are writable by contract.
                unsafe { $first.write(pair.0) };
                // SAFETY: the second output is writable by contract; core call succeeded.
                unsafe { $second.write(pair.1) };
                Ok(())
            })();
            // SAFETY: detail is null or a valid disjoint writable struct, by contract.
            unsafe { finish(result, detail) }
        }
    };
}
export_spots!(rm_paraxial_mirror_spot_radii, f64);
export_spots!(rm_paraxial_mirror_spot_radii_f32, f32);
export_spots!(
    rm_paraxial_mode_matching_distances,
    f64,
    beam::mode_matching_distances,
    (waist_in, waist_out, focal_length, wavelength, index),
    (out_distance_in, out_distance_out)
);
export_spots!(
    rm_paraxial_mode_matching_distances_f32,
    f32,
    beam::mode_matching_distances,
    (waist_in, waist_out, focal_length, wavelength, index),
    (out_distance_in, out_distance_out)
);
export_spots!(
    rm_paraxial_achromat_powers,
    f64,
    lens::achromat_powers,
    (power, abbe_1, abbe_2),
    (out_power_1, out_power_2)
);
export_spots!(
    rm_paraxial_achromat_powers_f32,
    f32,
    lens::achromat_powers,
    (power, abbe_1, abbe_2),
    (out_power_1, out_power_2)
);
unsafe fn seidel_system<T: Float>(
    slices: [(*const T, usize); 3],
    rays: (*const RmParaxialRay<T>, *const RmParaxialRay<T>),
    out: *mut RmParaxialSeidelSums<T>,
) -> Result<(), Fault> {
    let [
        (curvatures, curvatures_len),
        (indices, indices_len),
        (gaps, gaps_len),
    ] = slices;
    let (marginal, chief) = rays;
    let names = &[
        "curvatures",
        "curvatures_len",
        "indices",
        "indices_len",
        "gaps",
        "gaps_len",
        "marginal",
        "chief",
        "out",
    ];
    check_pointer!(Input, curvatures, names);
    check_pointer!(Input, indices, names);
    check_pointer!(Input, gaps, names);
    check_pointer!(Ray, marginal, names);
    check_pointer!(Ray, chief, names);
    check_pointer!(Output, out, names);
    // Validate lengths before constructing slices, including their Rust byte-size limit.
    for ((_, len), name) in slices
        .into_iter()
        .zip(["curvatures_len", "indices_len", "gaps_len"])
    {
        if len > usize::try_from(isize::MAX).unwrap_or(0) / size_of::<T>() {
            return Err(Fault::new(
                positioned(RM_PARAXIAL_INVALID_INPUT, name, names),
                name,
                "slice byte length exceeds isize::MAX",
            ));
        }
    }
    // SAFETY: caller supplies initialized, aligned arrays of the declared lengths; nulls and sizes checked.
    let curvatures = unsafe { core::slice::from_raw_parts(curvatures, curvatures_len) };
    // SAFETY: caller supplies initialized, aligned indices of the declared length; null and size checked.
    let indices = unsafe { core::slice::from_raw_parts(indices, indices_len) };
    // SAFETY: caller supplies initialized, aligned gaps of the declared length; null and size checked.
    let gaps = unsafe { core::slice::from_raw_parts(gaps, gaps_len) };
    let marginal = read_input!(Ray, marginal);
    let chief = read_input!(Ray, chief);
    // SAFETY: output is writable by contract; invoke finishes the core read before writing it.
    unsafe {
        invoke(out, names, || {
            ricemath_paraxial::seidel::system_seidel(curvatures, indices, gaps, marginal, chief)
        })
    }
}
macro_rules! seidel_result {
    ($detail:ident, $out:ident; $($array:ident, $len:ident),+; $marginal:ident, $chief:ident) => {{
        // SAFETY: caller provides documented validity; helper checks nulls and byte lengths.
        let result = unsafe { seidel_system([$(( $array, $len )),+], ($marginal, $chief), $out) };
        // SAFETY: caller provides a disjoint writable detail, or null.
        unsafe { finish(result, $detail) }
    }};
}
/// System Seidel sums in input length units, with dimensionless indices and slopes.
///
/// # Safety
/// Arrays must be non-null, aligned and readable for their lengths, even when empty.
/// Rays must be non-null and readable; out must be non-null, aligned and writable.
/// Inputs may overlap out; detail is null or writable and disjoint from all arguments.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_paraxial_system_seidel(
    curvatures: *const f64,
    curvatures_len: usize,
    indices: *const f64,
    indices_len: usize,
    gaps: *const f64,
    gaps_len: usize,
    marginal: *const RmParaxialRay<f64>,
    chief: *const RmParaxialRay<f64>,
    out: *mut RmParaxialSeidelSums<f64>,
    detail: *mut RmParaxialErrorDetail,
) -> i32 {
    seidel_result!(detail, out; curvatures, curvatures_len, indices, indices_len, gaps, gaps_len; marginal, chief)
}
/// System Seidel sums in input length units, with dimensionless indices and slopes.
///
/// # Safety
/// Arrays must be non-null, aligned and readable for their lengths, even when empty.
/// Rays must be non-null and readable; out must be non-null, aligned and writable.
/// Inputs may overlap out; detail is null or writable and disjoint from all arguments.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_paraxial_system_seidel_f32(
    curvatures: *const f32,
    curvatures_len: usize,
    indices: *const f32,
    indices_len: usize,
    gaps: *const f32,
    gaps_len: usize,
    marginal: *const RmParaxialRay<f32>,
    chief: *const RmParaxialRay<f32>,
    out: *mut RmParaxialSeidelSums<f32>,
    detail: *mut RmParaxialErrorDetail,
) -> i32 {
    seidel_result!(detail, out; curvatures, curvatures_len, indices, indices_len, gaps, gaps_len; marginal, chief)
}
unsafe fn system<T: Float>(
    elements: *const RmParaxialRayMatrix<T>,
    elements_len: usize,
    out: *mut RmParaxialRayMatrix<T>,
) -> Result<(), Fault> {
    let names = &["elements", "elements_len", "out"];
    check_pointer!(RayMatrix, elements, names);
    check_pointer!(RayMatrix, out, names);
    let length_fault = || Fault {
        expected: Some(64),
        found: u64::try_from(elements_len).ok(),
        ..Fault::new(
            RM_PARAXIAL_INVALID_INPUT + 512,
            "elements_len",
            "must not be greater than 64",
        )
    };
    if elements_len > RM_PARAXIAL_MAX_ELEMENTS {
        return Err(length_fault());
    }
    // SAFETY: non-null elements points to elements_len initialized aligned structs, by contract.
    let source = unsafe { core::slice::from_raw_parts(elements, elements_len) };
    let mut storage = [RayMatrix::identity(); RM_PARAXIAL_MAX_ELEMENTS];
    for (target, value) in storage.iter_mut().zip(source) {
        *target = (*value).into();
    }
    let Some(slice) = storage.get(..elements_len) else {
        return Err(length_fault());
    };
    // SAFETY: output was checked; input elements have been copied before any output write.
    unsafe {
        invoke(out, names, || {
            ricemath_paraxial::matrix::system_matrix(slice)
        })
    }
}
/// Compose up to 64 elements; B is a length and C an inverse length.
///
/// # Safety
/// `elements` must be non-null, aligned and readable for `elements_len` initialized elements;
/// `out` must be aligned and writable. Input and output may overlap.
/// `detail` is null, or aligned and valid for a write of one struct, and it does not
/// overlap another argument. The library does not check overlap. A thread or task
/// uses its own struct for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_paraxial_system_matrix(
    elements: *const RmParaxialRayMatrix<f64>,
    elements_len: usize,
    out: *mut RmParaxialRayMatrix<f64>,
    detail: *mut RmParaxialErrorDetail,
) -> i32 {
    // SAFETY: caller provides the validity required by system; it checks nulls and the length cap.
    let result = unsafe { system(elements, elements_len, out) };
    // SAFETY: the caller guarantees a valid disjoint detail struct, or null.
    unsafe { finish(result, detail) }
}
/// Compose up to 64 elements in f32; B is a length and C an inverse length.
///
/// # Safety
/// Same pointer requirements as `rm_paraxial_system_matrix`, for f32 elements.
/// `detail` is null, or aligned and valid for a write of one struct, and it does not
/// overlap another argument. The library does not check overlap. A thread or task
/// uses its own struct for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_paraxial_system_matrix_f32(
    elements: *const RmParaxialRayMatrix<f32>,
    elements_len: usize,
    out: *mut RmParaxialRayMatrix<f32>,
    detail: *mut RmParaxialErrorDetail,
) -> i32 {
    // SAFETY: caller provides the validity required by system; it checks nulls and the length cap.
    let result = unsafe { system(elements, elements_len, out) };
    // SAFETY: the caller guarantees a valid disjoint detail struct, or null.
    unsafe { finish(result, detail) }
}
/// Extract the low-byte error kind from a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated name of a status code's kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_error_kind_name(code: i32) -> *const c_char {
    match rm_paraxial_error_kind(code) {
        RM_PARAXIAL_OK => c"ok",
        RM_PARAXIAL_INVALID_INPUT => c"invalid_input",
        RM_PARAXIAL_NO_VALUE => c"no_value",
        RM_PARAXIAL_NULL_POINTER => c"null_pointer",
        RM_PARAXIAL_PANIC => c"panic",
        RM_PARAXIAL_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the core version as a static NUL-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_version() -> *const c_char {
    static VERSION: [u8; ricemath_paraxial::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_paraxial::VERSION.len() + 1];
        let mut source = ricemath_paraxial::VERSION.as_bytes();
        let mut output: &mut [u8] = &mut bytes;
        while let (Some((value, rest)), Some((target, tail))) =
            (source.split_first(), output.split_first_mut())
        {
            *target = *value;
            source = rest;
            output = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::{ffi::CStr, ptr};
    use ricemath_paraxial::matrix;
    macro_rules! check {
        ($function:ident($($arg:expr),*) => $status:expr) => {
            check!($function($($arg),*) => $status, ptr::null_mut());
        };
        ($function:ident($($arg:expr),*) => $status:expr, $detail:expr) => {{
            // SAFETY: test arguments are live aligned values, or nulls rejected before access.
            let status = unsafe { $function($($arg,)* $detail) };
            assert_eq!(status, $status);
        }};
    }
    macro_rules! precision_tests {
        ($test:ident: $t:ty; $prop:ident, $lens:ident, $mirror:ident, $interface:ident, $compose:ident, $trace:ident, $det:ident, $system:ident) => {
            mod $test {
                use super::*;
                type M = RmParaxialRayMatrix<$t>;
                fn bits(actual: M, expected: RayMatrix<$t>) {
                    let values = [RayMatrix::from(actual), expected];
                    let [actual, expected] = values.map(|m| [m.a, m.b, m.c, m.d].map(<$t>::to_bits));
                    assert_eq!(actual, expected);
                }
                #[test]
                fn core_bits() {
                    let mut out = M::from(RayMatrix::identity());
                    check!($prop(0.25, &raw mut out) => 0);
                    bits(out, matrix::propagation(0.25).unwrap());
                    check!($lens(0.5, &raw mut out) => 0);
                    bits(out, matrix::thin_lens(0.5).unwrap());
                    check!($mirror(-0.01, &raw mut out) => 0);
                    bits(out, matrix::curved_mirror(-0.01).unwrap());
                    check!($interface(0.02, 1.0, 1.5, &raw mut out) => 0);
                    bits(out, matrix::curved_interface(0.02, 1.0, 1.5).unwrap());
                    let first = M::from(matrix::propagation(0.25).unwrap());
                    let second = M::from(matrix::thin_lens(0.5).unwrap());
                    check!($compose(&raw const second, &raw const first, &raw mut out) => 0);
                    bits(out, matrix::compose(second.into(), first.into()).unwrap());
                    let ray = RmParaxialRay::from(Ray::new(1e-3, 0.01));
                    let mut traced = ray;
                    check!($trace(&raw const out, &raw const ray, &raw mut traced) => 0);
                    let expected = matrix::trace_ray(out.into(), ray.into()).unwrap();
                    assert_eq!(
                        [traced.height.to_bits(), traced.slope.to_bits()],
                        [expected.height.to_bits(), expected.slope.to_bits()]
                    );
                    let interface = M::from(matrix::curved_interface(0.02, 1.0, 1.5).unwrap());
                    let mut det: $t = 0.0;
                    check!($det(&raw const interface, &raw mut det) => 0);
                    assert_eq!(
                        det.to_bits(),
                        matrix::determinant(interface.into()).unwrap().to_bits()
                    );
                    let elements = [
                        matrix::propagation(0.5).unwrap(),
                        matrix::thin_lens(0.5).unwrap(),
                        matrix::propagation(0.5).unwrap(),
                    ];
                    let c_elements = elements.map(M::from);
                    check!($system(c_elements.as_ptr(), c_elements.len(), &raw mut out) => 0);
                    bits(out, matrix::system_matrix(&elements).unwrap());
                    check!($system(c_elements.as_ptr(), 0, &raw mut out) => 0);
                    bits(out, RayMatrix::identity());
                }
                #[test]
                fn error_details() {
                    let marker = M::from(RayMatrix::identity());
                    let mut out = marker;
                    let mut det: $t = 17.0;
                    let elements = [marker; 65];
                    let mut detail = dirty_detail();
                    check!($lens(0.0, &raw mut out) => 257, &raw mut detail);
                    texts(&detail, 257, "focal_length", "must not be 0");
                    assert_eq!(detail.set, 0);
                    bits(out, marker.into());
                    detail = dirty_detail();
                    check!($interface(0.02, 1.0, -1.0, &raw mut out) => 769, &raw mut detail);
                    texts(&detail, 769, "index_after", "must be greater than 0");
                    assert_eq!(detail.set, 0);
                    bits(out, marker.into());
                    detail = dirty_detail();
                    check!($det(ptr::null(), &raw mut det) => 259, &raw mut detail);
                    texts(&detail, 259, "m", "the pointer is null");
                    assert_eq!(detail.set, 0);
                    let expected: $t = 17.0;
                    assert_eq!(det.to_bits(), expected.to_bits());
                    detail = dirty_detail();
                    check!($system(elements.as_ptr(), 65, &raw mut out) => 513, &raw mut detail);
                    texts(&detail, 513, "elements_len", "must not be greater than 64");
                    assert_eq!((detail.set, detail.expected, detail.found), (3, 64, 65));
                    bits(out, marker.into());
                    check!($prop(0.25, &raw mut out) => 0, &raw mut detail);
                    texts(&detail, 0, "", "");
                    assert_eq!(detail.set, 0);
                    let mut uninit = core::mem::MaybeUninit::uninit();
                    check!($lens(0.0, &raw mut out) => 257, uninit.as_mut_ptr());
                    // SAFETY: the preceding call writes the entire detail struct.
                    texts(&unsafe { uninit.assume_init() }, 257, "focal_length", "must not be 0");
                }
                #[test]
                fn invalid_inputs() {
                    let first = M::from(RayMatrix::identity());
                    let mut out = first;
                    let mut det: $t = 17.0;
                    let c_elements = [first; 65];
                    check!($lens(0.0, &raw mut out) => 257);
                    bits(out, first.into());
                    check!($interface(0.02, 1.0, -1.0, &raw mut out) => 769);
                    bits(out, first.into());
                    let bad = RayMatrix::new(<$t>::NAN, 0.0, 0.0, 1.0).into();
                    check!($compose(&raw const first, &raw const bad, &raw mut out) => 513);
                    bits(out, first.into());
                    check!($det(ptr::null(), &raw mut det) => 259);
                    let expected: $t = 17.0;
                    assert_eq!(det.to_bits(), expected.to_bits());
                    check!($prop(0.25, ptr::null_mut()) => 515);
                    check!($system(c_elements.as_ptr(), 65, &raw mut out) => 513);
                    bits(out, first.into());
                    check!($system(ptr::null(), 0, &raw mut out) => 259);
                    bits(out, first.into());
                }
            }
        };
    }
    precision_tests!(matrix_f64: f64; rm_paraxial_propagation, rm_paraxial_thin_lens, rm_paraxial_curved_mirror, rm_paraxial_curved_interface, rm_paraxial_compose, rm_paraxial_trace_ray, rm_paraxial_determinant, rm_paraxial_system_matrix);
    precision_tests!(matrix_f32: f32; rm_paraxial_propagation_f32, rm_paraxial_thin_lens_f32, rm_paraxial_curved_mirror_f32, rm_paraxial_curved_interface_f32, rm_paraxial_compose_f32, rm_paraxial_trace_ray_f32, rm_paraxial_determinant_f32, rm_paraxial_system_matrix_f32);

    macro_rules! optical_value {
        ($t:ty; $c:ident($($arg:expr),*) => $expected:expr) => {{
            let expected: $t = $expected.unwrap();
            let mut out: $t = 17.0;
            check!($c($($arg,)* &raw mut out) => 0);
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
        ($t:ty; $c:ident($($arg:expr),*) => $expected:expr; $kind:ident; $($field:ident),+) => {{
            let expected: $kind<$t> = $expected.unwrap();
            let mut out: c_type!($kind, $t) = expected.into();
            $(out.$field = 17.0;)+
            check!($c($($arg,)* &raw mut out) => 0);
            $(assert_eq!(out.$field.to_bits(), expected.$field.to_bits());)+
        }};
    }

    // Given valid, invalid and null-output calls, preserve core bits and caller storage.
    macro_rules! export_case {
        ($test:ident, $t:ty, $c:ident, $core:expr, ($($good:expr),*), ($($bad:expr),*), $marker:expr, $bits:expr, $code:expr, $null:expr) => {
            #[test]
            fn $test() {
                let mut out = $marker;
                let bits = $bits;
                let expected = ($core)($($good),*).unwrap();
                check!($c($($good,)* &raw mut out) => 0);
                assert_eq!(bits(out), bits(expected.into()));
                let marker = bits(out);
                let mut detail = dirty_detail();
                check!($c($($bad,)* &raw mut out) => $code, &raw mut detail);
                assert_eq!(detail.code, $code);
                assert_eq!(detail.field, fault_of(&($core)($($bad),*).unwrap_err(), &[]).detail().field);
                assert_eq!(bits(out), marker);
                check!($c($($good,)* ptr::null_mut()) => $null, &raw mut detail);
                assert_eq!(detail.code, $null);
                assert_eq!(bits(out), marker);
            }
        };
    }
    macro_rules! remaining_exports {
        ($test:ident, $t:ty; $zr:ident, $div:ident, $hg:ident, $lg:ident, $ach:ident, $pow:ident, $sys:ident) => {
            mod $test {
                use super::*;
                use ricemath_paraxial::{gaussian, lens, seidel};
                export_case!(rayleigh, $t, $zr, gaussian::rayleigh_range_m2::<$t>, (1.0, 1e-6, 1.0, 2.0), (1.0, 1e-6, 1.0, 0.0), 17.0, |v: $t| v.to_bits(), 1025, 1283);
                export_case!(divergence, $t, $div, gaussian::divergence_half_angle_m2::<$t>, (1.0, 1e-6, 1.0, 2.0), (1.0, 1e-6, 1.0, 0.0), 17.0, |v: $t| v.to_bits(), 1025, 1283);
                export_case!(hermite, $t, $hg, gaussian::gouy_phase_hermite_gauss::<$t>, (1.0, 1.0, 1, 0), (0.0, 1.0, 1, 0), 17.0, |v: $t| v.to_bits(), 257, 1283);
                export_case!(laguerre, $t, $lg, gaussian::gouy_phase_laguerre_gauss::<$t>, (1.0, 1.0, 0, -1), (0.0, 1.0, 0, -1), 17.0, |v: $t| v.to_bits(), 257, 1283);
                #[test]
                fn powers() {
                    let mut out: ($t, $t) = (17.0, 19.0);
                    let expected = lens::achromat_powers::<$t>(1.0, 60.0, 30.0).unwrap();
                    check!($ach(1.0, 60.0, 30.0, &raw mut out.0, &raw mut out.1) => 0);
                    assert_eq!([out.0, out.1].map(<$t>::to_bits), [expected.0, expected.1].map(<$t>::to_bits));
                    let mut detail = dirty_detail();
                    check!($ach(1.0, 60.0, 60.0, &raw mut out.0, &raw mut out.1) => 769, &raw mut detail);
                    texts(&detail, 769, "abbe_2", "must differ from abbe_1");
                    assert_eq!([out.0, out.1].map(<$t>::to_bits), [expected.0, expected.1].map(<$t>::to_bits));
                    check!($ach(1.0, 60.0, 30.0, ptr::null_mut(), &raw mut out.1) => 1027);
                    check!($ach(1.0, 60.0, 30.0, &raw mut out.0, ptr::null_mut()) => 1283);
                }
                export_case!(matrix_power, $t, $pow,
                    |m: &RmParaxialRayMatrix<$t>, n| matrix::matrix_power::<$t>((*m).into(), n),
                    (&RmParaxialRayMatrix::from(matrix::propagation::<$t>(0.5).unwrap()), 4),
                    (&RmParaxialRayMatrix { a: <$t>::NAN, b: 0.0, c: 0.0, d: 1.0 }, 0),
                    RmParaxialRayMatrix::from(matrix::propagation::<$t>(0.5).unwrap()),
                    |v: RmParaxialRayMatrix<$t>| [v.a, v.b, v.c, v.d].map(<$t>::to_bits), 257, 771);
                #[test]
                fn system_seidel_pointer_and_length_boundaries() {
                    let empty: [$t; 0] = [];
                    let indices: [$t; 1] = [1.0];
                    let ray = RmParaxialRay { height: 1.0, slope: 0.0 };
                    let marker = RmParaxialSeidelSums { spherical: 17.0, coma: 17.0, astigmatism: 17.0, petzval: 17.0, distortion: 17.0 };
                    let mut out = marker;
                    let mut detail = dirty_detail();
                    let bits = |v: RmParaxialSeidelSums<$t>| [v.spherical, v.coma, v.astigmatism, v.petzval, v.distortion].map(<$t>::to_bits);
                    // Given null inputs, reject each pointer before reading arrays or writing outputs.
                    for (c, i, g, marginal, chief, code, field) in [
                        (ptr::null(), indices.as_ptr(), empty.as_ptr(), &raw const ray, &raw const ray, 259, "curvatures"),
                        (empty.as_ptr(), ptr::null(), empty.as_ptr(), &raw const ray, &raw const ray, 771, "indices"),
                        (empty.as_ptr(), indices.as_ptr(), ptr::null(), &raw const ray, &raw const ray, 1283, "gaps"),
                        (empty.as_ptr(), indices.as_ptr(), empty.as_ptr(), ptr::null(), &raw const ray, 1795, "marginal"),
                        (empty.as_ptr(), indices.as_ptr(), empty.as_ptr(), &raw const ray, ptr::null(), 2051, "chief"),
                    ] {
                        check!($sys(c, 0, i, 1, g, 0, marginal, chief, &raw mut out) => code, &raw mut detail);
                        texts(&detail, code, field, "the pointer is null");
                        assert_eq!(bits(out), bits(marker));
                    }
                    // Given impossible byte lengths, reject them before forming a Rust slice.
                    for (nc, ni, ng, code, field) in [
                        (usize::MAX, 1, 0, 513, "curvatures_len"),
                        (0, usize::MAX, 0, 1025, "indices_len"),
                        (0, 1, usize::MAX, 1537, "gaps_len"),
                    ] {
                        check!($sys(empty.as_ptr(), nc, indices.as_ptr(), ni, empty.as_ptr(), ng, &ray, &ray, &raw mut out) => code, &raw mut detail);
                        texts(&detail, code, field, "slice byte length exceeds isize::MAX");
                        assert_eq!(bits(out), bits(marker));
                    }
                    // Given non-null empty arrays, an empty system has the core result bits.
                    let expected = seidel::system_seidel(&empty, &indices, &empty, ray.into(), ray.into()).unwrap();
                    check!($sys(empty.as_ptr(), 0, indices.as_ptr(), 1, empty.as_ptr(), 0, &ray, &ray, &raw mut out) => 0, &raw mut detail);
                    assert_eq!(bits(out), bits(expected.into()));
                    assert_eq!(detail, zero_detail());
                }
                #[test]
                fn system_seidel() {
                    let c: [$t; 1] = [0.02];
                    let indices: [$t; 2] = [1.0, 1.5];
                    let gaps: [$t; 0] = [];
                    let marginal = RmParaxialRay { height: 1e-3, slope: 0.0 };
                    let chief = RmParaxialRay { height: 0.0, slope: 0.01 };
                    let mut out = RmParaxialSeidelSums { spherical: 17.0, coma: 17.0, astigmatism: 17.0, petzval: 17.0, distortion: 17.0 };
                    let bits = |v: RmParaxialSeidelSums<$t>| [v.spherical, v.coma, v.astigmatism, v.petzval, v.distortion].map(<$t>::to_bits);
                    let expected = seidel::system_seidel(&c, &indices, &gaps, marginal.into(), chief.into()).unwrap();
                    check!($sys(c.as_ptr(), c.len(), indices.as_ptr(), indices.len(), gaps.as_ptr(), gaps.len(), &marginal, &chief, &raw mut out) => 0);
                    assert_eq!(bits(out), bits(expected.into()));
                    let mut detail = dirty_detail();
                    check!($sys(c.as_ptr(), c.len(), indices.as_ptr(), 1, gaps.as_ptr(), gaps.len(), &marginal, &chief, &raw mut out) => 769, &raw mut detail);
                    texts(&detail, 769, "indices", "expected s + 1 indices");
                    assert_eq!(bits(out), bits(expected.into()));
                    check!($sys(c.as_ptr(), c.len(), indices.as_ptr(), indices.len(), gaps.as_ptr(), gaps.len(), &marginal, &chief, ptr::null_mut()) => 2307);
                }
            }
        };
    }
    remaining_exports!(remaining_f64, f64; rm_paraxial_rayleigh_range_m2, rm_paraxial_divergence_half_angle_m2, rm_paraxial_gouy_phase_hermite_gauss, rm_paraxial_gouy_phase_laguerre_gauss, rm_paraxial_achromat_powers, rm_paraxial_matrix_power, rm_paraxial_system_seidel);
    remaining_exports!(remaining_f32, f32; rm_paraxial_rayleigh_range_m2_f32, rm_paraxial_divergence_half_angle_m2_f32, rm_paraxial_gouy_phase_hermite_gauss_f32, rm_paraxial_gouy_phase_laguerre_gauss_f32, rm_paraxial_achromat_powers_f32, rm_paraxial_matrix_power_f32, rm_paraxial_system_seidel_f32);
    macro_rules! added_exports {
        ($test:ident, $t:ty; $overlap:ident, $matching:ident, $image:ident, $from:ident, $stable:ident, $mode:ident, $phase:ident) => {
            mod $test {
                use super::*;
                use ricemath_paraxial::{beam, cardinal, cavity};
                #[test]
                fn mode_overlap() {
                    let q = RmParaxialComplex::<$t> { re: 0.0, im: 1.0 };
                    let bad_q = RmParaxialComplex { im: 0.0, ..q };
                    let mut out: $t = 17.0;
                    let expected = beam::mode_overlap::<$t>(q.into(), q.into()).unwrap();
                    check!($overlap(&q, &q, &raw mut out) => 0);
                    assert_eq!([out].map(<$t>::to_bits), [expected].map(<$t>::to_bits));
                    let marker = [out].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($overlap(&bad_q, &q, &raw mut out) => 257, &raw mut detail);
                    assert_eq!(detail.code, 257);
                    assert_eq!(detail.field, fault_of(&beam::mode_overlap::<$t>(bad_q.into(), q.into()).unwrap_err(), &[]).detail().field);
                    assert_eq!([out].map(<$t>::to_bits), marker);
                    check!($overlap(&q, &q, ptr::null_mut()) => 771, &raw mut detail);
                    assert_eq!(detail.code, 771);
                    assert_eq!([out].map(<$t>::to_bits), marker);
                }
                #[test]
                fn mode_matching_distances() {
                    let mut out: ($t, $t) = (17.0, 19.0);
                    let expected = beam::mode_matching_distances::<$t>(1.0, 1.0, <$t as Float>::PI, 1.0, 1.0).unwrap();
                    check!($matching(1.0, 1.0, <$t as Float>::PI, 1.0, 1.0, &raw mut out.0, &raw mut out.1) => 0);
                    assert_eq!([out.0, out.1].map(<$t>::to_bits), [expected.0, expected.1].map(<$t>::to_bits));
                    let marker = [out.0, out.1].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($matching(0.0, 1.0, 4.0, 1.0, 1.0, &raw mut out.0, &raw mut out.1) => 257, &raw mut detail);
                    assert_eq!(detail.code, 257);
                    assert_eq!(detail.field, fault_of(&beam::mode_matching_distances::<$t>(0.0, 1.0, 4.0, 1.0, 1.0).unwrap_err(), &[]).detail().field);
                    assert_eq!([out.0, out.1].map(<$t>::to_bits), marker);
                    check!($matching(1.0, 1.0, <$t as Float>::PI, 1.0, 1.0, &raw mut out.0, ptr::null_mut()) => 1795, &raw mut detail);
                    assert_eq!(detail.code, 1795);
                    assert_eq!([out.0, out.1].map(<$t>::to_bits), marker);
                    check!($matching(1.0, 1.0, 4.0, 1.0, 1.0, ptr::null_mut(), &raw mut out.1) => 1539);
                }
                #[test]
                fn system_image() {
                    let lens = RmParaxialRayMatrix::<$t> { a: 1.0, b: 0.0, c: -2.0, d: 1.0 };
                    let bad_m = RmParaxialRayMatrix::<$t> { a: <$t>::NAN, b: 0.0, c: 0.0, d: 1.0 };
                    let mut out: RmParaxialImage<$t> = RmParaxialImage { distance: 17.0, magnification: 19.0 };
                    let expected = cardinal::system_image::<$t>(lens.into(), -0.5).unwrap();
                    check!($image(&lens, -0.5, &raw mut out) => 0);
                    assert_eq!([out.distance, out.magnification].map(<$t>::to_bits), [expected.distance, expected.magnification].map(<$t>::to_bits));
                    let marker = [out.distance, out.magnification].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($image(&bad_m, -0.5, &raw mut out) => 257, &raw mut detail);
                    assert_eq!(detail.code, 257);
                    assert_eq!(detail.field, fault_of(&cardinal::system_image::<$t>(bad_m.into(), -0.5).unwrap_err(), &[]).detail().field);
                    assert_eq!([out.distance, out.magnification].map(<$t>::to_bits), marker);
                    check!($image(&lens, -0.5, ptr::null_mut()) => 771, &raw mut detail);
                    assert_eq!(detail.code, 771);
                    assert_eq!([out.distance, out.magnification].map(<$t>::to_bits), marker);
                }
                #[test]
                fn matrix_from_cardinal() {
                    let mut out: RmParaxialRayMatrix<$t> = RmParaxialRayMatrix { a: 17.0, b: 19.0, c: 23.0, d: 29.0 };
                    let expected = cardinal::matrix_from_cardinal::<$t>(2.0, 0.0, 0.0, 1.0, 1.0).unwrap();
                    check!($from(2.0, 0.0, 0.0, 1.0, 1.0, &raw mut out) => 0);
                    assert_eq!([out.a, out.b, out.c, out.d].map(<$t>::to_bits), [expected.a, expected.b, expected.c, expected.d].map(<$t>::to_bits));
                    let marker = [out.a, out.b, out.c, out.d].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($from(2.0, 0.0, 0.0, 0.0, 1.0, &raw mut out) => 1025, &raw mut detail);
                    assert_eq!(detail.code, 1025);
                    assert_eq!(detail.field, fault_of(&cardinal::matrix_from_cardinal::<$t>(2.0, 0.0, 0.0, 0.0, 1.0).unwrap_err(), &[]).detail().field);
                    assert_eq!([out.a, out.b, out.c, out.d].map(<$t>::to_bits), marker);
                    check!($from(2.0, 0.0, 0.0, 1.0, 1.0, ptr::null_mut()) => 1539, &raw mut detail);
                    assert_eq!(detail.code, 1539);
                    assert_eq!([out.a, out.b, out.c, out.d].map(<$t>::to_bits), marker);
                }
                #[test]
                fn round_trip_stability() {
                    let m = RmParaxialRayMatrix::<$t> { a: 0.0, b: 1.0, c: -1.0, d: -1.0 };
                    let bad_m = RmParaxialRayMatrix::<$t> { a: <$t>::NAN, b: 0.0, c: 0.0, d: 1.0 };
                    let mut out: $t = 17.0;
                    let expected = cavity::round_trip_stability::<$t>(m.into()).unwrap();
                    check!($stable(&m, &raw mut out) => 0);
                    assert_eq!([out].map(<$t>::to_bits), [expected].map(<$t>::to_bits));
                    let marker = [out].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($stable(&bad_m, &raw mut out) => 257, &raw mut detail);
                    assert_eq!(detail.code, 257);
                    assert_eq!(detail.field, fault_of(&cavity::round_trip_stability::<$t>(bad_m.into()).unwrap_err(), &[]).detail().field);
                    assert_eq!([out].map(<$t>::to_bits), marker);
                    check!($stable(&m, ptr::null_mut()) => 515, &raw mut detail);
                    assert_eq!(detail.code, 515);
                    assert_eq!([out].map(<$t>::to_bits), marker);
                }
                #[test]
                fn round_trip_q() {
                    let m = RmParaxialRayMatrix::<$t> { a: 0.0, b: 1.0, c: -1.0, d: -1.0 };
                    let bad_m = RmParaxialRayMatrix::<$t> { a: <$t>::NAN, b: 0.0, c: 0.0, d: 1.0 };
                    let mut out: RmParaxialComplex<$t> = RmParaxialComplex { re: 17.0, im: 19.0 };
                    let expected = cavity::round_trip_q::<$t>(m.into()).unwrap();
                    check!($mode(&m, &raw mut out) => 0);
                    assert_eq!([out.re, out.im].map(<$t>::to_bits), [expected.re, expected.im].map(<$t>::to_bits));
                    let marker = [out.re, out.im].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($mode(&bad_m, &raw mut out) => 257, &raw mut detail);
                    assert_eq!(detail.code, 257);
                    assert_eq!(detail.field, fault_of(&cavity::round_trip_q::<$t>(bad_m.into()).unwrap_err(), &[]).detail().field);
                    assert_eq!([out.re, out.im].map(<$t>::to_bits), marker);
                    check!($mode(&m, ptr::null_mut()) => 515, &raw mut detail);
                    assert_eq!(detail.code, 515);
                    assert_eq!([out.re, out.im].map(<$t>::to_bits), marker);
                }
                #[test]
                fn round_trip_gouy() {
                    let m = RmParaxialRayMatrix::<$t> { a: 0.0, b: 1.0, c: -1.0, d: -1.0 };
                    let bad_m = RmParaxialRayMatrix::<$t> { a: <$t>::NAN, b: 0.0, c: 0.0, d: 1.0 };
                    let mut out: $t = 17.0;
                    let expected = cavity::round_trip_gouy::<$t>(m.into()).unwrap();
                    check!($phase(&m, &raw mut out) => 0);
                    assert_eq!([out].map(<$t>::to_bits), [expected].map(<$t>::to_bits));
                    let marker = [out].map(<$t>::to_bits);
                    let mut detail = dirty_detail();
                    check!($phase(&bad_m, &raw mut out) => 257, &raw mut detail);
                    assert_eq!(detail.code, 257);
                    assert_eq!(detail.field, fault_of(&cavity::round_trip_gouy::<$t>(bad_m.into()).unwrap_err(), &[]).detail().field);
                    assert_eq!([out].map(<$t>::to_bits), marker);
                    check!($phase(&m, ptr::null_mut()) => 515, &raw mut detail);
                    assert_eq!(detail.code, 515);
                    assert_eq!([out].map(<$t>::to_bits), marker);
                }
            }
        };
    }
    added_exports!(added_f64, f64; rm_paraxial_mode_overlap, rm_paraxial_mode_matching_distances, rm_paraxial_system_image, rm_paraxial_matrix_from_cardinal, rm_paraxial_round_trip_stability, rm_paraxial_round_trip_q, rm_paraxial_round_trip_gouy);
    added_exports!(added_f32, f32; rm_paraxial_mode_overlap_f32, rm_paraxial_mode_matching_distances_f32, rm_paraxial_system_image_f32, rm_paraxial_matrix_from_cardinal_f32, rm_paraxial_round_trip_stability_f32, rm_paraxial_round_trip_q_f32, rm_paraxial_round_trip_gouy_f32);
    macro_rules! optical_tests {
        ($test:ident: $t:ty; $zr:ident, $radius:ident, $curvature:ident, $gouy:ident, $divergence:ident, $from_beam:ident, $q:ident, $after:ident, $g:ident, $waist:ident, $spots:ident, $phase:ident, $matrix:ident, $focal:ident, $image:ident, $cardinal:ident, $seidel:ident) => {
            mod $test {
                use super::*;
                use ricemath_paraxial::{beam, cardinal, cavity, gaussian, lens, seidel};
                #[test]
                fn gaussian_bits() {
                    optical_value!($t; $zr(1e-3, 633e-9, 1.0) => gaussian::rayleigh_range(1e-3, 633e-9, 1.0));
                    optical_value!($t; $radius(1e-3, 4.96, 1.0) => gaussian::beam_radius(1e-3, 4.96, 1.0));
                    optical_value!($t; $curvature(4.96, 1.0) => gaussian::wavefront_curvature(4.96, 1.0));
                    optical_value!($t; $gouy(4.96, 1.0) => gaussian::gouy_phase(4.96, 1.0));
                    optical_value!($t; $divergence(1e-3, 633e-9, 1.0) => gaussian::divergence_half_angle(1e-3, 633e-9, 1.0));
                    optical_value!($t; $from_beam(2e-3, 0.1, 633e-9, 1.0) => gaussian::waist_from_beam(2e-3, 0.1, 633e-9, 1.0); Waist; radius, position);
                }
                #[test]
                fn beam_and_cavity_bits() {
                    let propagation = RmParaxialRayMatrix::from(matrix::propagation::<$t>(1.0).unwrap());
                    let q: RmParaxialComplex<$t> = RmParaxialComplex::from(Complex::new(0.5, 2.0));
                    optical_value!($t; $q(&raw const propagation, &raw const q) => beam::transform_q(propagation.into(), q.into()); Complex; re, im);
                    let lens = RmParaxialRayMatrix::from(matrix::thin_lens::<$t>(0.5).unwrap());
                    let waist: RmParaxialWaist<$t> = RmParaxialWaist::from(Waist::new(1e-3, -1.0));
                    optical_value!($t; $after(&raw const lens, &raw const waist, 633e-9, 1.0, 1.0) => beam::waist_after_system(lens.into(), waist.into(), 633e-9, 1.0, 1.0); Waist; radius, position);
                    optical_value!($t; $g(0.5, 1.0) => cavity::g_parameter(0.5, 1.0));
                    optical_value!($t; $waist(0.5, 1.0, 1.0, 633e-9) => cavity::cavity_waist(0.5, 1.0, 1.0, 633e-9); Waist; radius, position);
                    optical_value!($t; $phase(0.5, 1.0, 1.0) => cavity::gouy_phase_one_pass(0.5, 1.0, 1.0));
                    let (mut first, mut second): ($t, $t) = (17.0, 19.0);
                    check!($spots(0.5, 1.0, 1.0, 633e-9, &raw mut first, &raw mut second) => 0);
                    let expected = cavity::mirror_spot_radii::<$t>(0.5, 1.0, 1.0, 633e-9).unwrap();
                    assert_eq!((first.to_bits(), second.to_bits()), (expected.0.to_bits(), expected.1.to_bits()));
                }
                #[test]
                fn lens_cardinal_seidel_bits() {
                    optical_value!($t; $matrix(0.02, -0.02, 0.005, 1.5, 1.0) => lens::thick_lens_matrix::<$t>(0.02, -0.02, 0.005, 1.5, 1.0); RayMatrix; a, b, c, d);
                    optical_value!($t; $focal(0.02, -0.02, 0.005, 1.5, 1.0) => lens::thick_lens_focal_length(0.02, -0.02, 0.005, 1.5, 1.0));
                    optical_value!($t; $image(0.1, -0.3) => lens::thin_lens_image(0.1, -0.3); Image; distance, magnification);
                    let m = RmParaxialRayMatrix::from(lens::thick_lens_matrix::<$t>(0.02, -0.02, 0.005, 1.5, 1.0).unwrap());
                    optical_value!($t; $cardinal(&raw const m, 1.0, 1.0) => cardinal::cardinal_points(m.into(), 1.0, 1.0); CardinalPoints; power, front_focal_point, back_focal_point, front_principal_point, back_principal_point, front_nodal_point, back_nodal_point);
                    let marginal: RmParaxialRay<$t> = RmParaxialRay::from(Ray::new(1e-3, 0.0));
                    let chief: RmParaxialRay<$t> = RmParaxialRay::from(Ray::new(0.0, 0.01));
                    optical_value!($t; $seidel(0.02, 1.0, 1.5, &raw const marginal, &raw const chief) => seidel::surface_seidel(0.02, 1.0, 1.5, marginal.into(), chief.into()); SeidelSums; spherical, coma, astigmatism, petzval, distortion);
                }
                #[test]
                fn errors_preserve_outputs_and_details() {
                    let mut waist: RmParaxialWaist<$t> = RmParaxialWaist { radius: 17.0, position: 19.0 };
                    let mut scalar: $t = 17.0;
                    let marginal: RmParaxialRay<$t> = RmParaxialRay::from(Ray::new(1e-3, 0.0));
                    let chief: RmParaxialRay<$t> = RmParaxialRay::from(Ray::new(<$t>::NAN, 0.01));
                    let mut sums: RmParaxialSeidelSums<$t> = RmParaxialSeidelSums { spherical: 17.0, coma: 17.0, astigmatism: 17.0, petzval: 17.0, distortion: 17.0 };
                    let mut points = RmParaxialCardinalPoints::from(cardinal::cardinal_points(matrix::thin_lens::<$t>(0.5).unwrap(), 1.0, 1.0).unwrap());
                    let marker = points;
                    let mut detail = dirty_detail();
                    for with_detail in [true, false] {
                        let detail_ptr = if with_detail { &raw mut detail } else { ptr::null_mut() };
                        check!($waist(2.0, 1.0, 1.0, 633e-9, &raw mut waist) => 2, detail_ptr);
                        assert!(matches!(cavity::cavity_waist::<$t>(2.0, 1.0, 1.0, 633e-9), Err(Error::NoValue { reason: "the cavity is not stable" })));
                        if with_detail { texts(&detail, 2, "", "the cavity is not stable"); assert_eq!(detail.set, 0); }
                        check!($zr(1e-3, -1.0, 1.0, &raw mut scalar) => 513, detail_ptr);
                        if with_detail { texts(&detail, 513, "wavelength", "must be greater than 0"); assert_eq!(detail.set, 0); }
                        check!($seidel(0.02, 1.0, 1.5, &raw const marginal, &raw const chief, &raw mut sums) => 1281, detail_ptr);
                        if with_detail { texts(&detail, 1281, "chief", "the height and the slope must be finite"); assert_eq!(detail.set, 0); }
                        check!($spots(0.5, 1.0, 1.0, 633e-9, &raw mut scalar, ptr::null_mut()) => 1539, detail_ptr);
                        if with_detail { texts(&detail, 1539, "out_mirror_2", "the pointer is null"); assert_eq!(detail.set, 0); }
                        check!($cardinal(ptr::null(), 1.0, 1.0, &raw mut points) => 259, detail_ptr);
                    }
                    assert_eq!([waist.radius, waist.position, scalar].map(<$t>::to_bits), [17.0, 19.0, 17.0].map(<$t>::to_bits));
                    assert_eq!([sums.spherical, sums.coma, sums.astigmatism, sums.petzval, sums.distortion].map(<$t>::to_bits), [17.0; 5].map(<$t>::to_bits));
                    assert_eq!([points.power, points.front_focal_point, points.back_focal_point, points.front_principal_point, points.back_principal_point, points.front_nodal_point, points.back_nodal_point].map(<$t>::to_bits), [marker.power, marker.front_focal_point, marker.back_focal_point, marker.front_principal_point, marker.back_principal_point, marker.front_nodal_point, marker.back_nodal_point].map(<$t>::to_bits));
                }
                #[test]
                fn mirror_outputs_are_ordered_and_atomic() {
                    let (mut first, mut second): ($t, $t) = (17.0, 19.0);
                    let mut detail = dirty_detail();
                    check!($spots(0.5, 1.0, 0.5, 633e-9, &raw mut first, &raw mut second) => 0, &raw mut detail);
                    let expected = cavity::mirror_spot_radii::<$t>(0.5, 1.0, 0.5, 633e-9).unwrap();
                    assert_eq!((first.to_bits(), second.to_bits()), (expected.0.to_bits(), expected.1.to_bits()));
                    texts(&detail, 0, "", "");
                    assert_eq!(detail.set, 0);
                    for (length, wavelength, status) in [(2.0, 633e-9, 2), (0.5, -1.0, 1025)] {
                        first = 17.0;
                        second = 19.0;
                        check!($spots(length, 1.0, 1.0, wavelength, &raw mut first, &raw mut second) => status);
                        assert_eq!([first, second].map(<$t>::to_bits), [17.0, 19.0].map(<$t>::to_bits));
                    }
                    check!($spots(0.5, 1.0, 1.0, 633e-9, ptr::null_mut(), &raw mut second) => 1283, &raw mut detail);
                    texts(&detail, 1283, "out_mirror_1", "the pointer is null");
                    let marker: $t = 19.0;
                    assert_eq!(second.to_bits(), marker.to_bits());
                    check!($spots(-1.0, 1.0, 1.0, -1.0, ptr::null_mut(), ptr::null_mut()) => 1283);
                }
                #[test]
                fn result_layouts() {
                    assert_eq!(size_of::<RmParaxialImage<$t>>(), 2 * size_of::<$t>());
                    assert_eq!(offset_of!(RmParaxialImage<$t>, magnification), size_of::<$t>());
                    assert_eq!(size_of::<RmParaxialCardinalPoints<$t>>(), 7 * size_of::<$t>());
                    assert_eq!(offset_of!(RmParaxialCardinalPoints<$t>, back_nodal_point), 6 * size_of::<$t>());
                    assert_eq!(size_of::<RmParaxialSeidelSums<$t>>(), 5 * size_of::<$t>());
                    assert_eq!(offset_of!(RmParaxialSeidelSums<$t>, distortion), 4 * size_of::<$t>());
                }
            }
        };
    }
    optical_tests!(optical_f64: f64; rm_paraxial_rayleigh_range, rm_paraxial_beam_radius, rm_paraxial_wavefront_curvature, rm_paraxial_gouy_phase, rm_paraxial_divergence_half_angle, rm_paraxial_waist_from_beam, rm_paraxial_transform_q, rm_paraxial_waist_after_system, rm_paraxial_g_parameter, rm_paraxial_cavity_waist, rm_paraxial_mirror_spot_radii, rm_paraxial_gouy_phase_one_pass, rm_paraxial_thick_lens_matrix, rm_paraxial_thick_lens_focal_length, rm_paraxial_thin_lens_image, rm_paraxial_cardinal_points, rm_paraxial_surface_seidel);
    optical_tests!(optical_f32: f32; rm_paraxial_rayleigh_range_f32, rm_paraxial_beam_radius_f32, rm_paraxial_wavefront_curvature_f32, rm_paraxial_gouy_phase_f32, rm_paraxial_divergence_half_angle_f32, rm_paraxial_waist_from_beam_f32, rm_paraxial_transform_q_f32, rm_paraxial_waist_after_system_f32, rm_paraxial_g_parameter_f32, rm_paraxial_cavity_waist_f32, rm_paraxial_mirror_spot_radii_f32, rm_paraxial_gouy_phase_one_pass_f32, rm_paraxial_thick_lens_matrix_f32, rm_paraxial_thick_lens_focal_length_f32, rm_paraxial_thin_lens_image_f32, rm_paraxial_cardinal_points_f32, rm_paraxial_surface_seidel_f32);
    fn dirty_detail() -> RmParaxialErrorDetail {
        RmParaxialErrorDetail {
            code: 99,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn text<const N: usize>(bytes: &[c_char; N], expected: &str) {
        let bytes = bytes.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap()).unwrap(),
            expected
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }
    fn texts(detail: &RmParaxialErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(detail.code, code);
        text(&detail.field, field);
        text(&detail.reason, reason);
        assert_eq!(detail.index, 0);
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        if detail.set == 0 {
            assert_eq!((detail.expected, detail.found), (0, 0));
        }
    }
    #[test]
    fn detail_layout() {
        type D = RmParaxialErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!(
            [
                offset_of!(D, code),
                offset_of!(D, set),
                offset_of!(D, expected),
                offset_of!(D, found),
                offset_of!(D, index),
                offset_of!(D, expected_value),
                offset_of!(D, found_value),
                offset_of!(D, field),
                offset_of!(D, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }
    #[test]
    fn core_faults_and_text_boundaries() {
        let error = Error::InvalidInput {
            name: "first",
            reason: "each element must be finite",
        };
        let detail = fault_of(&error, &["second", "first", "out"]).detail();
        texts(&detail, 513, "first", "each element must be finite");
        assert_eq!(detail.set, 0);
        texts(
            &fault_of(&error, &[]).detail(),
            1,
            "first",
            "each element must be finite",
        );
        texts(
            &fault_of(&Error::NoValue { reason: "r" }, &[]).detail(),
            2,
            "",
            "r",
        );
        for (source, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            text(&Fault::new(1, source, source).detail().field, expected);
        }
        let prefix = "12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901";
        let mut buffer = [0; 128];
        copy_text(
            &mut buffer,
            concat!(
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901",
                "é"
            ),
        );
        text(&buffer, prefix.get(..127).unwrap());
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut out = 17.0_f64;
        // SAFETY: output is live and aligned; the closure panics before writing it.
        let result = unsafe {
            invoke(&raw mut out, &[], || -> Call<f64> {
                std::panic::resume_unwind(Box::new(()))
            })
        };
        let mut detail = dirty_detail();
        // SAFETY: detail is live, aligned, writable and does not overlap out.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 4);
        texts(&detail, 4, "", "the library had an internal error");
        assert_eq!(out.to_bits(), 17.0_f64.to_bits());
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_threads() {
        let handles = ["focal_length", "index_after", "m", "elements_len"].map(|field| {
            std::thread::spawn(move || {
                let mut detail = dirty_detail();
                let mut out = RmParaxialRayMatrix::from(RayMatrix::identity());
                let mut det = 17.0;
                let elements = [out; 65];
                match field {
                    "focal_length" => { check!(rm_paraxial_thin_lens(0.0, &raw mut out) => 257, &raw mut detail); }
                    "index_after" => { check!(rm_paraxial_curved_interface(0.02, 1.0, -1.0, &raw mut out) => 769, &raw mut detail); }
                    "m" => { check!(rm_paraxial_determinant(ptr::null(), &raw mut det) => 259, &raw mut detail); }
                    _ => { check!(rm_paraxial_system_matrix(elements.as_ptr(), 65, &raw mut out) => 513, &raw mut detail); }
                }
                text(&detail.field, field);
                detail
            })
        });
        for (handle, expected) in handles.into_iter().zip([257, 769, 259, 513]) {
            assert_eq!(handle.join().unwrap().code, expected);
        }
    }
    #[test]
    fn status_and_strings() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        let error = Error::InvalidInput {
            name: "other",
            reason: "r",
        };
        assert_eq!(error_code(&error, &["m"]), 1);
        for (code, expected) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (257, c"invalid_input"),
            (99, c"unknown"),
        ] {
            assert_eq!(rm_paraxial_error_kind(code), code & 255);
            // SAFETY: the function returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_paraxial_error_kind_name(code)) };
            assert_eq!(actual, expected);
        }
        // SAFETY: the version function returns a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_paraxial_version()) };
        assert_eq!(version.to_bytes(), ricemath_paraxial::VERSION.as_bytes());
    }
    #[test]
    fn layouts() {
        use super::{
            RmParaxialComplex as C, RmParaxialRay as R, RmParaxialRayMatrix as M,
            RmParaxialWaist as W,
        };
        fn layout<T>(unit: usize) {
            assert_eq!(size_of::<M<T>>(), 4 * unit);
            assert_eq!(offset_of!(M<T>, b), unit);
            assert_eq!(offset_of!(M<T>, c), 2 * unit);
            assert_eq!(offset_of!(M<T>, d), 3 * unit);
            for pair in [
                (size_of::<R<T>>(), offset_of!(R<T>, slope)),
                (size_of::<C<T>>(), offset_of!(C<T>, im)),
                (size_of::<W<T>>(), offset_of!(W<T>, position)),
            ] {
                assert_eq!(pair, (2 * unit, unit));
            }
        }
        layout::<f64>(8);
        layout::<f32>(4);
    }
}
