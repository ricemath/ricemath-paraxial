//! Exact-number transport for the generated wasm forms.
use super::*;
use core::ops::{Deref, DerefMut};

struct RatioReader<'a> {
    reader: Reader<'a, f64>,
    ratios: &'a [i64],
}

impl Deref for RatioReader<'_> {
    type Target = Reader<'static, f64>;
    fn deref(&self) -> &Self::Target {
        unreachable!()
    }
}
