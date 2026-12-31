//! Allocation-free conversion at the exact-number C boundary.
use super::{
    Fault, RM_PARAXIAL_INVALID_INPUT, RM_PARAXIAL_NO_VALUE, RM_PARAXIAL_NULL_POINTER,
    RM_PARAXIAL_PANIC,
};
use ricemath_paraxial::{ExactNumber, Fraction};

/// Signed exact ratio. Zero denominator is invalid; negative denominators are accepted.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

pub(super) fn pointer(null: bool, position: i32, field: &'static str) -> Result<(), Fault> {
    if null {
        Err(Fault::new(
            RM_PARAXIAL_NULL_POINTER + 256 * position,
            field,
            "the pointer is null",
        ))
    } else {
        Ok(())
    }
}

pub(super) fn validate(
    value: RmRatio,
    exact: bool,
    position: i32,
    field: &'static str,
) -> Result<(), Fault> {
    let invalid = || {
        Fault::new(
            RM_PARAXIAL_INVALID_INPUT + 256 * position,
            field,
            "denominator must be nonzero; rounded integers must fit f64 exactly",
        )
    };
    let fraction =
        Fraction::new(i128::from(value.num), i128::from(value.den)).ok_or_else(invalid)?;
    if !exact && fraction.denom() == 1 {
        let integer = fraction.numer();
        let fits = i64::try_from(integer)
            .ok()
            .and_then(ExactNumber::to_f64)
            .or_else(|| u64::try_from(integer).ok().and_then(ExactNumber::to_f64));
        if fits.is_none() {
            return Err(invalid());
        }
    }
    Ok(())
}

pub(super) fn narrow(value: Fraction) -> Result<RmRatio, Fault> {
    let overflow = || {
        Fault::new(
            RM_PARAXIAL_NO_VALUE,
            "",
            "exact result does not fit rm_ratio",
        )
    };
    Ok(RmRatio {
        num: i64::try_from(value.numer()).map_err(|_| overflow())?,
        den: i64::try_from(value.denom()).map_err(|_| overflow())?,
    })
}

pub(super) fn boundary(call: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call))
            .unwrap_or_else(|_| Err(Fault::new(RM_PARAXIAL_PANIC, "", "internal error")))
    }
    #[cfg(not(feature = "std"))]
    call()
}
