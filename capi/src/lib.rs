//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_paraxial::{Complex, Error, Float, Ray, RayMatrix, Waist};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // A firmware image links one Rust static library, which must hold the handler.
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

fn positioned(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|input| *input == name)
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|k| k.checked_mul(256))
        .and_then(|offset| kind.checked_add(offset))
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

unsafe fn invoke<R, C: From<R>>(
    out: *mut C,
    inputs: &[&str],
    call: impl FnOnce() -> Result<R, Error>,
) -> i32 {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return RM_PARAXIAL_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = call();
    match result {
        Ok(value) => {
            // SAFETY: the caller provides a valid writable output; inputs have already been read.
            unsafe {
                out.write(value.into());
            }
            RM_PARAXIAL_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}

macro_rules! c_type {
    (T, $t:ty) => { $t };
    (RayMatrix, $t:ty) => { RmParaxialRayMatrix<$t> };
    (Ray, $t:ty) => { RmParaxialRay<$t> };
    (Complex, $t:ty) => { RmParaxialComplex<$t> };
    (Waist, $t:ty) => { RmParaxialWaist<$t> };
}
macro_rules! input_type {
    (T, $t:ty) => { $t };
    ($kind:ident, $t:ty) => { *const c_type!($kind, $t) };
}
macro_rules! check_pointer {
    (T, $arg:ident, $names:ident) => {};
    ($kind:ident, $arg:ident, $names:ident) => {
        if $arg.is_null() {
            return positioned(RM_PARAXIAL_NULL_POINTER, stringify!($arg), $names);
        }
    };
}
macro_rules! read_input {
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: input_type!($kind, $t),)* out: *mut c_type!($out, $t)) -> i32 {
            let names = &[$(stringify!($arg),)* "out"];
            $(check_pointer!($kind, $arg, names);)*
            if out.is_null() { return positioned(RM_PARAXIAL_NULL_POINTER, "out", names); }
            $(let $arg = read_input!($kind, $arg);)*
            // SAFETY: output was checked and is writable by the caller's contract.
            unsafe { invoke(out, names, || ricemath_paraxial::$module::$core($($arg),*)) }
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

unsafe fn system<T: Float>(
    elements: *const RmParaxialRayMatrix<T>,
    elements_len: usize,
    out: *mut RmParaxialRayMatrix<T>,
) -> i32 {
    if elements.is_null() {
        return RM_PARAXIAL_NULL_POINTER + 256;
    }
    if out.is_null() {
        return RM_PARAXIAL_NULL_POINTER + 768;
    }
    if elements_len > RM_PARAXIAL_MAX_ELEMENTS {
        return RM_PARAXIAL_INVALID_INPUT + 512;
    }
    // SAFETY: non-null elements points to elements_len initialized aligned structs, by contract.
    let source = unsafe { core::slice::from_raw_parts(elements, elements_len) };
    let mut storage = [RayMatrix::identity(); RM_PARAXIAL_MAX_ELEMENTS];
    let Some(slice) = storage.get_mut(..elements_len) else {
        return RM_PARAXIAL_INVALID_INPUT + 512;
    };
    for (target, value) in slice.iter_mut().zip(source) {
        *target = (*value).into();
    }
    // SAFETY: output was checked; input elements have been copied before any output write.
    unsafe {
        invoke(out, &["elements", "elements_len", "out"], || {
            ricemath_paraxial::matrix::system_matrix(slice)
        })
    }
}

/// Compose up to 64 elements; B is a length and C an inverse length.
///
/// # Safety
/// `elements` must be non-null, aligned and readable for `elements_len` initialized elements
/// (at most 64); `out` must be aligned and writable. Input and output may overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_paraxial_system_matrix(
    elements: *const RmParaxialRayMatrix<f64>,
    elements_len: usize,
    out: *mut RmParaxialRayMatrix<f64>,
) -> i32 {
    // SAFETY: caller provides the validity required by system; it checks nulls and the length cap.
    unsafe { system(elements, elements_len, out) }
}

/// Compose up to 64 elements in f32; B is a length and C an inverse length.
///
/// # Safety
/// Same pointer requirements as `rm_paraxial_system_matrix`, for f32 elements.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_paraxial_system_matrix_f32(
    elements: *const RmParaxialRayMatrix<f32>,
    elements_len: usize,
    out: *mut RmParaxialRayMatrix<f32>,
) -> i32 {
    // SAFETY: caller provides the validity required by system; it checks nulls and the length cap.
    unsafe { system(elements, elements_len, out) }
}

/// Extract the low-byte error kind from a status code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_error_kind(code: i32) -> i32 {
    code & 255
}

/// Return the static NUL-terminated name of a status code's kind.
#[must_use]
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
#[must_use]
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
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    use ricemath_paraxial::matrix;

    macro_rules! call {
        ($function:ident($($arg:expr),*)) => {{
            // SAFETY: test arguments are live aligned values, or nulls rejected before access.
            unsafe { $function($($arg),*) }
        }};
    }
    macro_rules! precision_tests {
        ($test:ident, $t:ty, $prop:ident, $lens:ident, $mirror:ident, $interface:ident, $compose:ident, $trace:ident, $det:ident, $system:ident) => {
            mod $test {
                use super::*;
                fn bits(actual: RmParaxialRayMatrix<$t>, expected: RayMatrix<$t>) {
                    let actual = [actual.a, actual.b, actual.c, actual.d].map(<$t>::to_bits);
                    let expected =
                        [expected.a, expected.b, expected.c, expected.d].map(<$t>::to_bits);
                    assert_eq!(actual, expected);
                }
                #[test]
                fn core_bits() {
                    let mut out = RmParaxialRayMatrix::from(RayMatrix::<$t>::identity());

                    assert_eq!(call!($prop(0.25, &raw mut out)), 0);
                    bits(out, matrix::propagation(0.25).unwrap());
                    assert_eq!(call!($lens(0.5, &raw mut out)), 0);
                    bits(out, matrix::thin_lens(0.5).unwrap());
                    assert_eq!(call!($mirror(-0.01, &raw mut out)), 0);
                    bits(out, matrix::curved_mirror(-0.01).unwrap());
                    assert_eq!(call!($interface(0.02, 1.0, 1.5, &raw mut out)), 0);
                    bits(out, matrix::curved_interface(0.02, 1.0, 1.5).unwrap());
                    let first = RmParaxialRayMatrix::from(matrix::propagation(0.25).unwrap());
                    let second = RmParaxialRayMatrix::from(matrix::thin_lens(0.5).unwrap());
                    assert_eq!(
                        call!($compose(&raw const second, &raw const first, &raw mut out)),
                        0
                    );
                    bits(out, matrix::compose(second.into(), first.into()).unwrap());
                    let ray = RmParaxialRay {
                        height: 1e-3,
                        slope: 0.01,
                    };
                    let mut traced = ray;
                    assert_eq!(
                        call!($trace(&raw const out, &raw const ray, &raw mut traced)),
                        0
                    );
                    let expected = matrix::trace_ray(out.into(), ray.into()).unwrap();
                    assert_eq!(
                        [traced.height.to_bits(), traced.slope.to_bits()],
                        [expected.height.to_bits(), expected.slope.to_bits()]
                    );
                    let interface = RmParaxialRayMatrix::from(
                        matrix::curved_interface(0.02, 1.0, 1.5).unwrap(),
                    );
                    let mut det: $t = 0.0;
                    assert_eq!(call!($det(&raw const interface, &raw mut det)), 0);
                    assert_eq!(
                        det.to_bits(),
                        matrix::determinant(interface.into()).unwrap().to_bits()
                    );
                    let elements = [
                        matrix::propagation(0.5).unwrap(),
                        matrix::thin_lens(0.5).unwrap(),
                        matrix::propagation(0.5).unwrap(),
                    ];
                    let c_elements = elements.map(RmParaxialRayMatrix::from);
                    assert_eq!(
                        call!($system(c_elements.as_ptr(), c_elements.len(), &raw mut out)),
                        0
                    );
                    bits(out, matrix::system_matrix(&elements).unwrap());
                    assert_eq!(call!($system(c_elements.as_ptr(), 0, &raw mut out)), 0);
                    bits(out, RayMatrix::identity());
                }
                #[test]
                fn invalid_inputs() {
                    let first = RmParaxialRayMatrix::from(RayMatrix::<$t>::identity());
                    let second = first;
                    let marker = first;
                    let mut out = marker;
                    let mut det: $t = 17.0;
                    let c_elements = [first; 65];
                    assert_eq!(call!($lens(0.0, &raw mut out)), 257);
                    bits(out, marker.into());
                    assert_eq!(call!($interface(0.02, 1.0, -1.0, &raw mut out)), 769);
                    bits(out, marker.into());
                    let bad = RmParaxialRayMatrix {
                        a: <$t>::NAN,
                        ..first
                    };
                    assert_eq!(
                        call!($compose(&raw const second, &raw const bad, &raw mut out)),
                        513
                    );
                    bits(out, marker.into());
                    assert_eq!(call!($det(ptr::null(), &raw mut det)), 259);
                    assert_eq!(call!($prop(0.25, ptr::null_mut())), 515);
                    assert_eq!(call!($system(c_elements.as_ptr(), 65, &raw mut out)), 513);
                    bits(out, marker.into());
                    assert_eq!(call!($system(ptr::null(), 0, &raw mut out)), 259);
                    bits(out, marker.into());
                }
            }
        };
    }
    precision_tests!(
        matrix_f64,
        f64,
        rm_paraxial_propagation,
        rm_paraxial_thin_lens,
        rm_paraxial_curved_mirror,
        rm_paraxial_curved_interface,
        rm_paraxial_compose,
        rm_paraxial_trace_ray,
        rm_paraxial_determinant,
        rm_paraxial_system_matrix
    );
    precision_tests!(
        matrix_f32,
        f32,
        rm_paraxial_propagation_f32,
        rm_paraxial_thin_lens_f32,
        rm_paraxial_curved_mirror_f32,
        rm_paraxial_curved_interface_f32,
        rm_paraxial_compose_f32,
        rm_paraxial_trace_ray_f32,
        rm_paraxial_determinant_f32,
        rm_paraxial_system_matrix_f32
    );

    #[test]
    fn status_and_strings() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "other",
                    reason: "r"
                },
                &["m"]
            ),
            1
        );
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
        macro_rules! layout {
            ($t:ty, $unit:expr) => {
                let sizes = [
                    size_of::<RmParaxialRayMatrix<$t>>(),
                    size_of::<RmParaxialRay<$t>>(),
                    size_of::<RmParaxialComplex<$t>>(),
                    size_of::<RmParaxialWaist<$t>>(),
                ];
                assert_eq!(sizes, [4 * $unit, 2 * $unit, 2 * $unit, 2 * $unit]);
                let offsets = [
                    offset_of!(RmParaxialRayMatrix<$t>, b),
                    offset_of!(RmParaxialRayMatrix<$t>, c),
                    offset_of!(RmParaxialRayMatrix<$t>, d),
                    offset_of!(RmParaxialRay<$t>, slope),
                    offset_of!(RmParaxialComplex<$t>, im),
                    offset_of!(RmParaxialWaist<$t>, position),
                ];
                assert_eq!(offsets, [$unit, 2 * $unit, 3 * $unit, $unit, $unit, $unit]);
            };
        }
        layout!(f64, 8);
        layout!(f32, 4);
    }
}
