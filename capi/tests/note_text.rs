//! Given measured-output notes, when decoded by `rm_paraxial_note_text`, then the static text names
//! the kind and the zero-based input position.
use core::ffi::CStr;
use ricemath_paraxial_capi::rm_paraxial_note_text;

fn text(note: i32) -> String {
    // SAFETY: the function returns a static NUL-terminated string.
    unsafe { CStr::from_ptr(rm_paraxial_note_text(note)) }
        .to_string_lossy()
        .into_owned()
}

/// Given note zero, when decoded, then there is no report.
#[test]
fn zero_is_no_report() {
    assert_eq!(text(0), "no report");
}

/// Given kinds 1 and 2 at several positions, when decoded, then text names kind and position.
#[test]
fn kinds_and_positions() {
    assert_eq!(text(1 + 256), "near_limit: input position 0");
    assert_eq!(text(1 + 256 * 4), "near_limit: input position 3");
    assert_eq!(text(2 + 256), "unavailable: input position 0");
    assert_eq!(text(2 + 256 * 16), "unavailable: input position 15");
    assert_eq!(text(1 + 256 * 17), "near_limit: input position above 15");
    assert_eq!(text(2 + 256 * 40), "unavailable: input position above 15");
}

/// Given an unknown kind or a kind without position, when decoded, then the text is "unknown note".
#[test]
fn unknown_notes() {
    assert_eq!(text(7 + 256), "unknown note");
    assert_eq!(text(1), "unknown note");
    assert_eq!(text(-1), "unknown note");
}
