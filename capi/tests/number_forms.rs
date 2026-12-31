//! C exact-number boundaries preserve outputs and report caller-owned errors.
use core::ptr;
use ricemath_paraxial_capi::number_forms::*;
use ricemath_paraxial_capi::*;

#[test]
fn rounded_integer_rejects_loss_above_two_to_53() {
    let mut out = 42.0;
    // SAFETY: output is aligned and writable; null detail is allowed.
    let code =
        unsafe { rm_paraxial_gouy_phase_i64(9_007_199_254_740_993, 1, &mut out, ptr::null_mut()) };
    assert_eq!(rm_paraxial_error_kind(code), RM_PARAXIAL_INVALID_INPUT);
    assert_eq!(out.to_bits(), 42.0_f64.to_bits());
}

#[test]
fn exact_ratio_and_invalid_denominator() {
    let mut out = RmRatio { num: 42, den: 1 };
    // SAFETY: output is aligned and writable; null detail is allowed.
    let code = unsafe {
        rm_paraxial_axial_colour_ratio(
            RmRatio { num: 100, den: 1 },
            RmRatio { num: 50, den: 1 },
            &mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, RmRatio { num: 2, den: 1 });
    // SAFETY: same valid output; invalid numbers remain ordinary input data.
    let code = unsafe {
        rm_paraxial_axial_colour_ratio(
            RmRatio { num: 100, den: 0 },
            RmRatio { num: 50, den: 1 },
            &mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_paraxial_error_kind(code), RM_PARAXIAL_INVALID_INPUT);
    assert_eq!(out, RmRatio { num: 2, den: 1 });
}
