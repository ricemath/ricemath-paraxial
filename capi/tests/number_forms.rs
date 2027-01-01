//! C exact-number boundaries preserve outputs and report caller-owned errors.
use core::ptr;
use ricemath_paraxial_capi::number_forms::*;
use ricemath_paraxial_capi::*;

#[test]
fn rounded_integer_rejects_loss_above_two_to_53() {
    let mut out = 42.0;
    // SAFETY: output is aligned and writable; null detail is allowed.
    let code = unsafe {
        rm_paraxial_gouy_phase_i64(9_007_199_254_740_993, 1, &raw mut out, ptr::null_mut())
    };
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
            &raw mut out,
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
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_paraxial_error_kind(code), RM_PARAXIAL_INVALID_INPUT);
    assert_eq!(out, RmRatio { num: 2, den: 1 });
}

#[test]
fn exact_integer_preserves_large_value_and_reports_ratio_overflow() {
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: output is writable and aligned; null detail is allowed.
    let code = unsafe {
        rm_paraxial_axial_colour_i64(9_007_199_254_740_993, 1, &raw mut out, ptr::null_mut())
    };
    assert_eq!(code, 0);
    assert_eq!(
        out,
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1
        }
    );
    // SAFETY: the same output remains valid. This exact quotient exceeds i64.
    let code = unsafe {
        rm_paraxial_axial_colour_ratio(
            RmRatio {
                num: i64::MAX,
                den: 1,
            },
            RmRatio { num: 1, den: 2 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_paraxial_error_kind(code), RM_PARAXIAL_NO_VALUE);
    assert_eq!(out.num, 9_007_199_254_740_993);
}

#[test]
fn rounded_ratio_rejects_large_integer_and_accepts_negative_denominator() {
    let mut out = 42.0;
    // SAFETY: output is writable and aligned; null detail is allowed.
    let code = unsafe {
        rm_paraxial_gouy_phase_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
            RmRatio { num: 1, den: 1 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_PARAXIAL_INVALID_INPUT + 256);
    assert_eq!(out.to_bits(), 42.0_f64.to_bits());
    // SAFETY: output is writable and aligned; null detail is allowed.
    let code = unsafe {
        rm_paraxial_gouy_phase_ratio(
            RmRatio { num: -1, den: -1 },
            RmRatio { num: 1, den: 1 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.to_bits(),
        ricemath_paraxial::gouy_phase(1.0_f64, 1.0)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn single_precision_overflow_preserves_output() {
    let mut out = 42.0_f32;
    // SAFETY: output is writable and aligned; null detail is allowed.
    let code = unsafe {
        rm_paraxial_rayleigh_range_f32(f32::MAX, 1.0, 1.0, &raw mut out, ptr::null_mut())
    };
    assert_ne!(code, 0);
    assert_eq!(out.to_bits(), 42.0_f32.to_bits());
    // SAFETY: same valid output; infinity represents an input beyond the float range.
    let code =
        unsafe { rm_paraxial_gouy_phase_f32(f32::INFINITY, 1.0, &raw mut out, ptr::null_mut()) };
    assert_eq!(rm_paraxial_error_kind(code), RM_PARAXIAL_INVALID_INPUT);
    assert_eq!(out.to_bits(), 42.0_f32.to_bits());
}

#[test]
fn null_outputs_precede_conversion_and_details_are_caller_owned() {
    let mut detail = core::mem::MaybeUninit::<RmParaxialErrorDetail>::uninit();
    // SAFETY: detail is disjoint writable storage; a null output is checked by the API.
    let code = unsafe {
        rm_paraxial_axial_colour_ratio(
            RmRatio { num: 1, den: 0 },
            RmRatio { num: 1, den: 1 },
            ptr::null_mut(),
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, RM_PARAXIAL_NULL_POINTER + 3 * 256);
    // SAFETY: every call initializes a non-null detail.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.code, code);
    assert_eq!(detail.field[0].to_ne_bytes(), [b'o']);
}

#[test]
fn generated_forms_cover_index_or_document_exclusion() {
    let root = env!("CARGO_MANIFEST_DIR");
    for script in ["gen_c_number_forms.py", "gen_capi.py"] {
        let output = std::process::Command::new("python3")
            .args(["-I", &format!("tools/{script}"), "--check"])
            .current_dir(std::path::Path::new(root).parent().unwrap())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{script}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn cobol_dispatch_defers_paired_forms_and_rejects_unknown_types() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let scratch = root
        .join("target")
        .join(format!("cobol-number-forms-{}", std::process::id()));
    for directory in [
        "cobol/tools",
        "cobol/copybooks",
        "cobol/tests",
        "capi/include",
        "tests/fixtures",
    ] {
        std::fs::create_dir_all(scratch.join(directory)).unwrap();
    }
    for file in [
        "cobol/tools/gen_dispatch.py",
        "capi/include/ricemath_paraxial.h",
        "tests/fixtures/values.tsv",
    ] {
        std::fs::copy(root.join(file), scratch.join(file)).unwrap();
    }
    let generate = || {
        std::process::Command::new("python3")
            .arg("-I")
            .arg(scratch.join("cobol/tools/gen_dispatch.py"))
            .output()
            .unwrap()
    };
    // Given the C number forms, when dispatch is generated, then bound calls stay unchanged.
    let output = generate();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read(scratch.join("cobol/tests/replay_dispatch.cob")).unwrap(),
        std::fs::read(root.join("cobol/tests/replay_dispatch.cob")).unwrap()
    );
    let header_path = scratch.join("capi/include/ricemath_paraxial.h");
    let header = std::fs::read_to_string(&header_path).unwrap();
    for (declaration, expected) in [
        (
            "int32_t rm_paraxial_probe_ratio(rm_ratio value);",
            "rm_ratio value in probe_ratio",
        ),
        (
            "int32_t rm_paraxial_probe(long double value);",
            "long double value in probe",
        ),
    ] {
        // Given an unpaired suffix or unknown type, when parsed, then generation still fails.
        std::fs::write(&header_path, format!("{header}\n{declaration}\n")).unwrap();
        let output = generate();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
    std::fs::remove_dir_all(scratch).unwrap();
}
