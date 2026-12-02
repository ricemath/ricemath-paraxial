//! Unit tests are written before the C boundary implementation.
#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    use ricemath_paraxial::matrix;

    macro_rules! precision_tests {
        ($test:ident, $t:ty, $prop:ident, $lens:ident, $mirror:ident, $interface:ident, $compose:ident, $trace:ident, $det:ident, $system:ident) => {
            #[test]
            fn $test() {
                fn bits(actual: RmParaxialRayMatrix<$t>, expected: RayMatrix<$t>) {
                    assert_eq!([actual.a.to_bits(), actual.b.to_bits(), actual.c.to_bits(), actual.d.to_bits()],
                        [expected.a.to_bits(), expected.b.to_bits(), expected.c.to_bits(), expected.d.to_bits()]);
                }
                let mut out = RmParaxialRayMatrix::from(RayMatrix::<$t>::identity());
                let marker = out;
                // SAFETY: all pointers below reference live, aligned values of the declared type.
                unsafe {
                    assert_eq!($prop(0.25, &raw mut out), 0);
                    bits(out, matrix::propagation(0.25).unwrap());
                    assert_eq!($lens(0.5, &raw mut out), 0);
                    bits(out, matrix::thin_lens(0.5).unwrap());
                    assert_eq!($mirror(-0.01, &raw mut out), 0);
                    bits(out, matrix::curved_mirror(-0.01).unwrap());
                    assert_eq!($interface(0.02, 1.0, 1.5, &raw mut out), 0);
                    bits(out, matrix::curved_interface(0.02, 1.0, 1.5).unwrap());
                    let first = RmParaxialRayMatrix::from(matrix::propagation(0.25).unwrap());
                    let second = RmParaxialRayMatrix::from(matrix::thin_lens(0.5).unwrap());
                    assert_eq!($compose(&raw const second, &raw const first, &raw mut out), 0);
                    bits(out, matrix::compose(second.into(), first.into()).unwrap());
                    let ray = RmParaxialRay { height: 1e-3, slope: 0.01 };
                    let mut traced = ray;
                    assert_eq!($trace(&raw const out, &raw const ray, &raw mut traced), 0);
                    let expected = matrix::trace_ray(out.into(), ray.into()).unwrap();
                    assert_eq!([traced.height.to_bits(), traced.slope.to_bits()], [expected.height.to_bits(), expected.slope.to_bits()]);
                    let interface = RmParaxialRayMatrix::from(matrix::curved_interface(0.02, 1.0, 1.5).unwrap());
                    let mut det: $t = 0.0;
                    assert_eq!($det(&raw const interface, &raw mut det), 0);
                    assert_eq!(det.to_bits(), matrix::determinant(interface.into()).unwrap().to_bits());
                    let elements = [matrix::propagation(0.5).unwrap(), matrix::thin_lens(0.5).unwrap(), matrix::propagation(0.5).unwrap()];
                    let c_elements = elements.map(RmParaxialRayMatrix::from);
                    assert_eq!($system(c_elements.as_ptr(), c_elements.len(), &raw mut out), 0);
                    bits(out, matrix::system_matrix(&elements).unwrap());
                    assert_eq!($system(c_elements.as_ptr(), 0, &raw mut out), 0);
                    bits(out, RayMatrix::identity());
                    out = marker;
                    assert_eq!($lens(0.0, &raw mut out), 257);
                    bits(out, marker.into());
                    assert_eq!($interface(0.02, 1.0, -1.0, &raw mut out), 769);
                    bits(out, marker.into());
                    let bad = RmParaxialRayMatrix { a: <$t>::NAN, ..first };
                    assert_eq!($compose(&raw const second, &raw const bad, &raw mut out), 513);
                    bits(out, marker.into());
                    assert_eq!($det(ptr::null(), &raw mut det), 259);
                    assert_eq!($prop(0.25, ptr::null_mut()), 515);
                    assert_eq!($system(c_elements.as_ptr(), 65, &raw mut out), 513);
                    bits(out, marker.into());
                    assert_eq!($system(ptr::null(), 0, &raw mut out), 259);
                    bits(out, marker.into());
                }
            }
        };
    }
    precision_tests!(matrix_f64, f64, rm_paraxial_propagation, rm_paraxial_thin_lens, rm_paraxial_curved_mirror, rm_paraxial_curved_interface, rm_paraxial_compose, rm_paraxial_trace_ray, rm_paraxial_determinant, rm_paraxial_system_matrix);
    precision_tests!(matrix_f32, f32, rm_paraxial_propagation_f32, rm_paraxial_thin_lens_f32, rm_paraxial_curved_mirror_f32, rm_paraxial_curved_interface_f32, rm_paraxial_compose_f32, rm_paraxial_trace_ray_f32, rm_paraxial_determinant_f32, rm_paraxial_system_matrix_f32);

    #[test]
    fn status_and_strings() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "other", reason: "r" }, &["m"]), 1);
        for (code, expected) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (257, c"invalid_input"), (99, c"unknown")] {
            assert_eq!(rm_paraxial_error_kind(code), code & 255);
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_paraxial_error_kind_name(code)) }, expected);
        }
        // SAFETY: the version function returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_paraxial_version()) }.to_bytes(), ricemath_paraxial::VERSION.as_bytes());
    }

    #[test]
    fn layouts() {
        macro_rules! layout {
            ($t:ty, $unit:expr) => {
                assert_eq!(size_of::<RmParaxialRayMatrix<$t>>(), 4 * $unit);
                assert_eq!(offset_of!(RmParaxialRayMatrix<$t>, b), $unit);
                assert_eq!(offset_of!(RmParaxialRayMatrix<$t>, c), 2 * $unit);
                assert_eq!(offset_of!(RmParaxialRayMatrix<$t>, d), 3 * $unit);
                assert_eq!(size_of::<RmParaxialRay<$t>>(), 2 * $unit);
                assert_eq!(offset_of!(RmParaxialRay<$t>, slope), $unit);
                assert_eq!(size_of::<RmParaxialComplex<$t>>(), 2 * $unit);
                assert_eq!(offset_of!(RmParaxialComplex<$t>, im), $unit);
                assert_eq!(size_of::<RmParaxialWaist<$t>>(), 2 * $unit);
                assert_eq!(offset_of!(RmParaxialWaist<$t>, position), $unit);
            };
        }
        layout!(f64, 8);
        layout!(f32, 4);
    }
}
