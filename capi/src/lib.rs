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
type Call<T> = Result<T, Error>;
unsafe fn invoke<R, C: From<R>>(p: *mut C, n: &[&str], f: impl FnOnce() -> Call<R>) -> i32 {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_PARAXIAL_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: the caller provides a valid writable output; inputs have already been read.
            unsafe { p.write(value.into()) };
            RM_PARAXIAL_OK
        }
        Err(e) => error_code(&e, n),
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
    let names = &["elements", "elements_len", "out"];
    check_pointer!(RayMatrix, elements, names);
    check_pointer!(RayMatrix, out, names);
    if elements_len > RM_PARAXIAL_MAX_ELEMENTS {
        return RM_PARAXIAL_INVALID_INPUT + 512;
    }
    // SAFETY: non-null elements points to elements_len initialized aligned structs, by contract.
    let source = unsafe { core::slice::from_raw_parts(elements, elements_len) };
    let mut storage = [RayMatrix::identity(); RM_PARAXIAL_MAX_ELEMENTS];
    for (target, value) in storage.iter_mut().zip(source) {
        *target = (*value).into();
    }
    let Some(slice) = storage.get(..elements_len) else {
        return RM_PARAXIAL_INVALID_INPUT + 512;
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
                    assert_eq!(detail, zero_detail());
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
    fn dirty_detail() -> RmParaxialErrorDetail {
        RmParaxialErrorDetail { code: 99, set: 31, expected: 9, found: 9, index: 9,
            expected_value: 9.0, found_value: 9.0, field: [1; 32], reason: [1; 128] }
    }
    fn text<const N: usize>(bytes: &[c_char; N], expected: &str) {
        let bytes = bytes.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(core::str::from_utf8(bytes.get(..end).unwrap()).unwrap(), expected);
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }
    fn texts(detail: &RmParaxialErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(detail.code, code);
        text(&detail.field, field);
        text(&detail.reason, reason);
        assert_eq!(detail.index, 0);
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        if detail.set == 0 { assert_eq!((detail.expected, detail.found), (0, 0)); }
    }
    #[test]
    fn detail_layout() {
        type D = RmParaxialErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!([offset_of!(D, code), offset_of!(D, set), offset_of!(D, expected),
            offset_of!(D, found), offset_of!(D, index), offset_of!(D, expected_value),
            offset_of!(D, found_value), offset_of!(D, field), offset_of!(D, reason)],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
    #[test]
    fn core_faults_and_text_boundaries() {
        let error = Error::InvalidInput { name: "first", reason: "each element must be finite" };
        let detail = fault_of(&error, &["second", "first", "out"]).detail();
        texts(&detail, 513, "first", "each element must be finite");
        assert_eq!(detail.set, 0);
        texts(&fault_of(&error, &[]).detail(), 1, "first", "each element must be finite");
        texts(&fault_of(&Error::NoValue { reason: "r" }, &[]).detail(), 2, "", "r");
        for (source, expected) in [
            ("1234567890123456789012345678901", "1234567890123456789012345678901"),
            ("12345678901234567890123456789012", "1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
            ("123456789012345678901234567890é", "123456789012345678901234567890"),
        ] {
            text(&Fault::new(1, source, source).detail().field, expected);
        }
        let long = "é".repeat(70);
        let mut buffer = [0; 128];
        copy_text(&mut buffer, &long);
        text(&buffer, &"é".repeat(63));
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut out = 17.0_f64;
        // SAFETY: output is live and aligned; the closure panics before writing it.
        let result = unsafe { invoke(&raw mut out, &[], || -> Call<f64> { assert!(false, "test panic"); Ok(0.0) }) };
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
                match field {
                    "focal_length" => { check!(rm_paraxial_thin_lens(0.0, &raw mut out) => 257, &raw mut detail); }
                    "index_after" => { check!(rm_paraxial_curved_interface(0.02, 1.0, -1.0, &raw mut out) => 769, &raw mut detail); }
                    "m" => { check!(rm_paraxial_determinant(ptr::null(), &raw mut det) => 259, &raw mut detail); }
                    _ => { check!(rm_paraxial_system_matrix(&raw const out, 65, &raw mut out) => 513, &raw mut detail); }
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
