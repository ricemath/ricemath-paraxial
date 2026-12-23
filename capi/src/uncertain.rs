//! Note text of the optional uncertainty interface. Kept apart from `lib.rs` so that the
//! generated plain header does not change.
use core::ffi::c_char;

macro_rules! texts {
    ($kind:literal; $($n:literal),+) => {
        [$(concat!($kind, ": input position ", $n, "\0")),+]
    };
}
const NEAR: [&str; 16] = texts!("near_limit"; 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
const UNAVAILABLE: [&str; 16] =
    texts!("unavailable"; 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);

/// Return static NUL-terminated text for a measured-output note.
///
/// A note is zero (no report) or `kind + 256 * (zero-based input position + 1)`, with kind 1
/// `near_limit` or 2 `unavailable`. Positions above 15 name the kind without the position.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"no report".as_ptr();
    }
    let table = match note & 255 {
        1 => &NEAR,
        2 => &UNAVAILABLE,
        _ => return c"unknown note".as_ptr(),
    };
    let position = note >> 8;
    if position < 1 {
        return c"unknown note".as_ptr();
    }
    match usize::try_from(position - 1)
        .ok()
        .and_then(|i| table.get(i))
    {
        Some(text) => text.as_ptr().cast(),
        None if note & 255 == 1 => c"near_limit: input position above 15".as_ptr(),
        None => c"unavailable: input position above 15".as_ptr(),
    }
}
