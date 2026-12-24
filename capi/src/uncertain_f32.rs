//! Single-precision measured calls (`_u`) and linked-input calls (`_propagate`) of the C library.
//!
//! Each call checks every pointer and every standard deviation first, runs the core call, and
//! writes the outputs only when the whole call succeeds.
use super::{
    Fault, RM_PARAXIAL_INVALID_INPUT, RM_PARAXIAL_NO_VALUE, RM_PARAXIAL_NULL_POINTER,
    RM_PARAXIAL_UNKNOWN_ERROR, RmParaxialErrorDetail, fault_of, finish, positioned,
};
use ricemath_paraxial::uncertain::{Field, Measured, Propagated, Unavailable, UncertainError};

/// A measured input: value and standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredF32 {
    /// The nominal value.
    pub value: f32,
    /// The standard deviation; zero means exact.
    pub std_dev: f32,
}
/// A measured output: value, standard deviation and a note (always last).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
    /// Zero, or `kind + 256 * (zero-based input position + 1)`.
    pub note: i32,
}
/// A C struct of `K` measured fields, for a handle-free record input.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredRecordF32<const K: usize>(pub [RmMeasuredF32; K]);

trait Flat {
    const K: usize;
    fn missing(&self) -> bool;
    /// # Safety
    /// A non-null pointer is valid for one aligned read.
    unsafe fn put(self, x: &mut [f32], s: &mut [f32], at: usize);
}
fn set(x: &mut [f32], s: &mut [f32], at: usize, m: RmMeasuredF32) {
    if let (Some(a), Some(b)) = (x.get_mut(at), s.get_mut(at)) {
        *a = m.value;
        *b = m.std_dev;
    }
}
impl Flat for RmMeasuredF32 {
    const K: usize = 1;
    fn missing(&self) -> bool {
        false
    }
    unsafe fn put(self, x: &mut [f32], s: &mut [f32], at: usize) {
        set(x, s, at, self);
    }
}
impl<const L: usize> Flat for *const RmMeasuredRecordF32<L> {
    const K: usize = L;
    fn missing(&self) -> bool {
        self.is_null()
    }
    unsafe fn put(self, x: &mut [f32], s: &mut [f32], at: usize) {
        // SAFETY: the pointer was checked for null; the caller guarantees a readable record.
        let record = unsafe { self.read() };
        for (k, m) in record.0.into_iter().enumerate() {
            set(x, s, at + k, m);
        }
    }
}

fn null_fault(name: &'static str, names: &[&str]) -> Fault {
    Fault::new(
        positioned(RM_PARAXIAL_NULL_POINTER, name, names),
        name,
        "the pointer is null",
    )
}
fn check_std(s: &[f32], names: &[&str]) -> Result<(), Fault> {
    for (v, name) in s.iter().zip(names) {
        if !(v.is_finite() && *v >= 0.0) {
            return Err(Fault::new(
                positioned(RM_PARAXIAL_INVALID_INPUT, name, names),
                "std_dev",
                "std_dev must be finite and not negative",
            ));
        }
    }
    Ok(())
}
fn uncertain_fault(e: UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault::new(
            positioned(RM_PARAXIAL_INVALID_INPUT, input, names),
            "std_dev",
            "std_dev must be finite and not negative",
        ),
        UncertainError::BadCorrelation { reason } => {
            Fault::new(RM_PARAXIAL_INVALID_INPUT, "corr", reason)
        }
        UncertainError::Unavailable(u) => Fault::new(RM_PARAXIAL_NO_VALUE, "", u.reason),
        UncertainError::Plain(p) => fault_of(&p, names),
        _ => Fault::new(RM_PARAXIAL_UNKNOWN_ERROR, "", "unknown uncertain error"),
    }
}
fn guard<R>(f: impl FnOnce() -> Result<R, UncertainError>, names: &[&str]) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault::new(
            super::RM_PARAXIAL_PANIC,
            "",
            "the library had an internal error",
        ));
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_err(|e| uncertain_fault(e, names))
}
fn at(m: &[Measured<f32>], k: usize) -> Measured<f32> {
    m.get(k).copied().unwrap_or_else(|| Measured::exact(0.0))
}
fn measured<const N: usize>(x: &[f32; N], s: &[f32; N]) -> [Measured<f32>; N] {
    let mut out = [Measured::exact(0.0); N];
    for ((o, v), d) in out.iter_mut().zip(x).zip(s) {
        *o = Measured::new(*v, *d).unwrap_or_else(|_| Measured::exact(*v));
    }
    out
}
fn note_of(field: &Field<f32>, names: &[&str], s: &[f32]) -> i32 {
    let code = |kind: i32, position: usize| {
        i32::try_from(position + 1)
            .ok()
            .and_then(|p| p.checked_mul(256)?.checked_add(kind))
            .unwrap_or(kind)
    };
    match field {
        Ok(u) => u.warning.map_or(0, |w| {
            code(1, names.iter().position(|n| *n == w.input).unwrap_or(0))
        }),
        Err(_) => code(2, s.iter().position(|d| *d > 0.0).unwrap_or(0)),
    }
}
fn render(field: &Field<f32>, names: &[&str], s: &[f32]) -> RmMeasuredOutF32 {
    let note = note_of(field, names, s);
    match field {
        Ok(u) => RmMeasuredOutF32 {
            value: u.value,
            std_dev: u.std_dev,
            note,
        },
        Err(_) => RmMeasuredOutF32 {
            value: f32::NAN,
            std_dev: f32::NAN,
            note,
        },
    }
}
/// Write rendered outputs to the output pointers; each pointer takes `count` consecutive fields.
///
/// # Safety
/// Every pointer is non-null and valid for `count` writes of its type.
unsafe fn write_outs(rendered: &[RmMeasuredOutF32], targets: &[(*mut RmMeasuredOutF32, usize)]) {
    let mut next = rendered.iter();
    for (p, count) in targets {
        for k in 0..*count {
            if let Some(v) = next.next() {
                // SAFETY: the pointer is checked and writable for `count` fields.
                unsafe { p.wrapping_add(k).write(*v) };
            }
        }
    }
}
/// Write the gradient rows output by input.
///
/// # Safety
/// `p` is null or valid for `N * M` writes.
unsafe fn write_grad<const N: usize, const M: usize>(p: *mut f32, g: &[[f32; N]; M]) {
    if p.is_null() {
        return;
    }
    for (i, row) in g.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            // SAFETY: the buffer holds `N * M` values by contract.
            unsafe { p.wrapping_add(i * N + j).write(*v) };
        }
    }
}
/// Read `N` values.
///
/// # Safety
/// `p` is non-null and valid for `N` reads.
unsafe fn read_arr<const N: usize>(p: *const f32) -> [f32; N] {
    let mut out = [0.0; N];
    for (k, o) in out.iter_mut().enumerate() {
        // SAFETY: the array holds `N` values by contract.
        *o = unsafe { p.wrapping_add(k).read() };
    }
    out
}
/// Read a row-major `N x N` matrix.
///
/// # Safety
/// `p` is non-null and valid for `N * N` reads.
unsafe fn read_corr<const N: usize>(p: *const f32) -> [[f32; N]; N] {
    let mut out = [[0.0; N]; N];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, o) in row.iter_mut().enumerate() {
            // SAFETY: the matrix holds `N * N` values by contract.
            *o = unsafe { p.wrapping_add(i * N + j).read() };
        }
    }
    out
}
fn pf<const N: usize>(f: Result<Propagated<f32, N>, Unavailable>) -> (Field<f32>, [f32; N]) {
    match f {
        Ok(p) => (Ok(p.output), p.gradient),
        Err(u) => (Err(u), [f32::NAN; N]),
    }
}
fn merge<const N: usize, const M: usize>(
    rows: [(Field<f32>, [f32; N]); M],
) -> ([Field<f32>; M], [[f32; N]; M]) {
    let mut fields = [Err(Unavailable { reason: "" }); M];
    let mut grads = [[0.0; N]; M];
    for ((f, g), (a, b)) in fields.iter_mut().zip(grads.iter_mut()).zip(rows) {
        *f = a;
        *g = b;
    }
    (fields, grads)
}

macro_rules! adapt_u {
    (one, $r:expr) => { [Ok($r)] };
    (arr, $r:expr) => { $r };
    (fields($($f:ident),+), $r:expr) => {{ let r = $r; [$(r.$f),+] }};
}
macro_rules! adapt_p {
    (one, $r:expr) => {{ let r = $r; ([Ok(r.output)], [r.gradient]) }};
    (arr, $r:expr) => {{ let r = $r; (r.outputs, r.gradient) }};
    (fields($($f:ident),+), $r:expr) => {{ let r = $r; merge([$(pf(r.$f)),+]) }};
}
macro_rules! call_args {
    ($f:path, $m:ident, $k:expr, ($($acc:expr),*), ($($int:ident),*);) => { $f($($acc,)* $($int),*) };
    ($f:path, $m:ident, $k:expr, ($($acc:expr),*), ($($int:ident),*); S $($rest:tt)*) => {
        call_args!($f, $m, $k + 1, ($($acc,)* at(&$m, $k)), ($($int),*); $($rest)*)
    };
    ($f:path, $m:ident, $k:expr, ($($acc:expr),*), ($($int:ident),*); M4 $($rest:tt)*) => {
        call_args!($f, $m, $k + 4, ($($acc,)* ricemath_paraxial::RayMatrix::new(at(&$m, $k), at(&$m, $k + 1), at(&$m, $k + 2), at(&$m, $k + 3))), ($($int),*); $($rest)*)
    };
    ($f:path, $m:ident, $k:expr, ($($acc:expr),*), ($($int:ident),*); R2 $($rest:tt)*) => {
        call_args!($f, $m, $k + 2, ($($acc,)* ricemath_paraxial::Ray::new(at(&$m, $k), at(&$m, $k + 1))), ($($int),*); $($rest)*)
    };
    ($f:path, $m:ident, $k:expr, ($($acc:expr),*), ($($int:ident),*); C2 $($rest:tt)*) => {
        call_args!($f, $m, $k + 2, ($($acc,)* ricemath_paraxial::Complex::new(at(&$m, $k), at(&$m, $k + 1))), ($($int),*); $($rest)*)
    };
    ($f:path, $m:ident, $k:expr, ($($acc:expr),*), ($($int:ident),*); A4 $($rest:tt)*) => {
        call_args!($f, $m, $k + 4, ($($acc,)* [at(&$m, $k), at(&$m, $k + 1), at(&$m, $k + 2), at(&$m, $k + 3)]), ($($int),*); $($rest)*)
    };
}
macro_rules! measured_export {
    (
        $doc:literal, $uname:ident, $pname:ident, $ufn:path, $pfn:path,
        args($($arg:ident: $aty:ty),*), ints($($iarg:ident: $ity:ty),*), call[$($kind:tt)*],
        names[$($name:literal),+], n $n:literal, m $m:literal,
        outs($($out:ident: $count:literal),+), adapt $($adapt:tt)+
    ) => {
        #[doc = $doc]
        ///
        /// Each output is written only when the status is 0. A note is zero or
        /// `kind + 256 * (zero-based input position + 1)`; see `rm_paraxial_note_text`.
        ///
        /// # Safety
        /// Non-null pointers are aligned and valid; outputs are writable and do not overlap;
        /// `detail` is null or a writable struct, disjoint from all other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $uname(
            $($arg: $aty,)* $($iarg: $ity,)* $($out: *mut RmMeasuredOutF32,)+
            detail: *mut RmParaxialErrorDetail,
        ) -> i32 {
            const NAMES: [&str; $n] = [$($name),+];
            let arg_names = [$(stringify!($arg),)* $(stringify!($out)),+];
            let result = (|| -> Result<(), Fault> {
                $(if Flat::missing(&$arg) { return Err(null_fault(stringify!($arg), &arg_names)); })*
                $(if $out.is_null() { return Err(null_fault(stringify!($out), &arg_names)); })+
                let mut x = [0.0_f32; $n];
                let mut s = [0.0_f32; $n];
                let mut at_k = 0_usize;
                $(
                    // SAFETY: null was checked above; the caller guarantees readable records.
                    unsafe { Flat::put($arg, &mut x, &mut s, at_k) };
                    at_k += <$aty as Flat>::K;
                )*
                let _ = at_k;
                check_std(&s, &NAMES)?;
                let ms = measured(&x, &s);
                let r = guard(|| call_args!($ufn, ms, 0, (), ($($iarg),*); $($kind)*), &NAMES)?;
                let fields: [Field<f32>; $m] = adapt_u!($($adapt)+, r);
                let mut rendered = [RmMeasuredOutF32 { value: 0.0, std_dev: 0.0, note: 0 }; $m];
                for (o, f) in rendered.iter_mut().zip(&fields) {
                    *o = render(f, &NAMES, &s);
                }
                // SAFETY: every output pointer was checked and is writable by contract.
                unsafe { write_outs(&rendered, &[$(($out, $count)),+]) };
                Ok(())
            })();
            // SAFETY: detail is null or a valid disjoint writable struct, by contract.
            unsafe { finish(result, detail) }
        }

        #[doc = $doc]
        ///
        /// `values` and `std_dev` hold the real inputs in plain order; `corr` is null (identity)
        /// or a row-major matrix; `out_grad` is null or receives the gradient output by input,
        /// row-major.
        ///
        /// # Safety
        /// Non-null pointers are aligned and valid for their lengths; outputs are writable;
        /// `detail` is null or writable and disjoint from all other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $pname(
            values: *const f32, std_dev: *const f32, corr: *const f32,
            $($iarg: $ity,)* $($out: *mut RmMeasuredOutF32,)+
            out_grad: *mut f32, detail: *mut RmParaxialErrorDetail,
        ) -> i32 {
            const NAMES: [&str; $n] = [$($name),+];
            let arg_names = ["values", "std_dev", "corr", $(stringify!($out),)+ "out_grad"];
            let result = (|| -> Result<(), Fault> {
                if values.is_null() { return Err(null_fault("values", &arg_names)); }
                if std_dev.is_null() { return Err(null_fault("std_dev", &arg_names)); }
                $(if $out.is_null() { return Err(null_fault(stringify!($out), &arg_names)); })+
                // SAFETY: both arrays are non-null and hold `N` values by contract.
                let (x, s) = unsafe { (read_arr::<$n>(values), read_arr::<$n>(std_dev)) };
                check_std(&s, &NAMES)?;
                let c = if corr.is_null() {
                    None
                } else {
                    // SAFETY: a non-null matrix holds `N * N` values by contract.
                    Some(unsafe { read_corr::<$n>(corr) })
                };
                let r = guard(|| $pfn(x, s, c $(, $iarg)*), &NAMES)?;
                let (fields, grad): ([Field<f32>; $m], [[f32; $n]; $m]) = adapt_p!($($adapt)+, r);
                let mut rendered = [RmMeasuredOutF32 { value: 0.0, std_dev: 0.0, note: 0 }; $m];
                for (o, f) in rendered.iter_mut().zip(&fields) {
                    *o = render(f, &NAMES, &s);
                }
                // SAFETY: every output pointer was checked and is writable by contract.
                unsafe { write_outs(&rendered, &[$(($out, $count)),+]) };
                // SAFETY: a non-null gradient buffer holds `N * M` values by contract.
                unsafe { write_grad(out_grad, &grad) };
                Ok(())
            })();
            // SAFETY: detail is null or a valid disjoint writable struct, by contract.
            unsafe { finish(result, detail) }
        }
    };
}
type M1 = RmMeasuredF32;
type Rec<const K: usize> = *const RmMeasuredRecordF32<K>;
use ricemath_paraxial::{beam, cardinal, cavity, gaussian, lens, matrix, seidel};

measured_export!("Free propagation matrix with measured distance.", rm_paraxial_propagation_f32_u, rm_paraxial_propagation_f32_propagate, matrix::propagation_u, matrix::propagation_propagate, args(distance: M1), ints(), call[S], names["distance"], n 1, m 4, outs(out: 4), adapt arr);
measured_export!("Thin lens matrix with measured focal length.", rm_paraxial_thin_lens_f32_u, rm_paraxial_thin_lens_f32_propagate, matrix::thin_lens_u, matrix::thin_lens_propagate, args(focal_length: M1), ints(), call[S], names["focal_length"], n 1, m 4, outs(out: 4), adapt arr);
measured_export!("Curved mirror matrix with measured curvature.", rm_paraxial_curved_mirror_f32_u, rm_paraxial_curved_mirror_f32_propagate, matrix::curved_mirror_u, matrix::curved_mirror_propagate, args(curvature: M1), ints(), call[S], names["curvature"], n 1, m 4, outs(out: 4), adapt arr);
measured_export!("Refracting interface matrix with measured inputs.", rm_paraxial_curved_interface_f32_u, rm_paraxial_curved_interface_f32_propagate, matrix::curved_interface_u, matrix::curved_interface_propagate, args(curvature: M1, index_before: M1, index_after: M1), ints(), call[S S S], names["curvature", "index_before", "index_after"], n 3, m 4, outs(out: 4), adapt arr);
measured_export!("Graded-index medium matrix with measured inputs.", rm_paraxial_grin_medium_f32_u, rm_paraxial_grin_medium_f32_propagate, matrix::grin_medium_u, matrix::grin_medium_propagate, args(length: M1, gradient: M1), ints(), call[S S], names["length", "gradient"], n 2, m 4, outs(out: 4), adapt arr);
measured_export!("Real ray after a straight path, measured inputs.", rm_paraxial_real_transfer_f32_u, rm_paraxial_real_transfer_f32_propagate, matrix::real_transfer_u, matrix::real_transfer_propagate, args(distance: M1, ray: Rec<2>), ints(), call[S S S], names["distance", "height", "slope"], n 3, m 2, outs(out: 2), adapt arr);
measured_export!("Refracted real ray, measured inputs.", rm_paraxial_real_refract_f32_u, rm_paraxial_real_refract_f32_propagate, matrix::real_refract_u, matrix::real_refract_propagate, args(curvature: M1, index_before: M1, index_after: M1, ray: Rec<2>), ints(), call[S S S S S], names["curvature", "index_before", "index_after", "height", "slope"], n 5, m 2, outs(out: 2), adapt arr);
measured_export!("Rayleigh range with measured inputs.", rm_paraxial_rayleigh_range_f32_u, rm_paraxial_rayleigh_range_f32_propagate, gaussian::rayleigh_range_u, gaussian::rayleigh_range_propagate, args(waist_radius: M1, wavelength: M1, index: M1), ints(), call[S S S], names["waist_radius", "wavelength", "index"], n 3, m 1, outs(out: 1), adapt one);
measured_export!("Beam radius with measured inputs.", rm_paraxial_beam_radius_f32_u, rm_paraxial_beam_radius_f32_propagate, gaussian::beam_radius_u, gaussian::beam_radius_propagate, args(waist_radius: M1, rayleigh_range: M1, z: M1), ints(), call[S S S], names["waist_radius", "rayleigh_range", "z"], n 3, m 1, outs(out: 1), adapt one);
measured_export!("Wavefront curvature with measured inputs.", rm_paraxial_wavefront_curvature_f32_u, rm_paraxial_wavefront_curvature_f32_propagate, gaussian::wavefront_curvature_u, gaussian::wavefront_curvature_propagate, args(rayleigh_range: M1, z: M1), ints(), call[S S], names["rayleigh_range", "z"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("Gouy phase with measured inputs.", rm_paraxial_gouy_phase_f32_u, rm_paraxial_gouy_phase_f32_propagate, gaussian::gouy_phase_u, gaussian::gouy_phase_propagate, args(rayleigh_range: M1, z: M1), ints(), call[S S], names["rayleigh_range", "z"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("Divergence half-angle with measured inputs.", rm_paraxial_divergence_half_angle_f32_u, rm_paraxial_divergence_half_angle_f32_propagate, gaussian::divergence_half_angle_u, gaussian::divergence_half_angle_propagate, args(waist_radius: M1, wavelength: M1, index: M1), ints(), call[S S S], names["waist_radius", "wavelength", "index"], n 3, m 1, outs(out: 1), adapt one);
measured_export!("Waist from beam radius and curvature, measured inputs.", rm_paraxial_waist_from_beam_f32_u, rm_paraxial_waist_from_beam_f32_propagate, gaussian::waist_from_beam_u, gaussian::waist_from_beam_propagate, args(beam_radius: M1, curvature: M1, wavelength: M1, index: M1), ints(), call[S S S S], names["beam_radius", "curvature", "wavelength", "index"], n 4, m 2, outs(out: 2), adapt arr);
measured_export!("M-squared Rayleigh range with measured inputs.", rm_paraxial_rayleigh_range_m2_f32_u, rm_paraxial_rayleigh_range_m2_f32_propagate, gaussian::rayleigh_range_m2_u, gaussian::rayleigh_range_m2_propagate, args(waist_radius: M1, wavelength: M1, index: M1, m2: M1), ints(), call[S S S S], names["waist_radius", "wavelength", "index", "m2"], n 4, m 1, outs(out: 1), adapt one);
measured_export!("M-squared divergence half-angle with measured inputs.", rm_paraxial_divergence_half_angle_m2_f32_u, rm_paraxial_divergence_half_angle_m2_f32_propagate, gaussian::divergence_half_angle_m2_u, gaussian::divergence_half_angle_m2_propagate, args(waist_radius: M1, wavelength: M1, index: M1, m2: M1), ints(), call[S S S S], names["waist_radius", "wavelength", "index", "m2"], n 4, m 1, outs(out: 1), adapt one);
measured_export!("Hermite-Gauss Gouy phase with measured inputs; orders are exact.", rm_paraxial_gouy_phase_hermite_gauss_f32_u, rm_paraxial_gouy_phase_hermite_gauss_f32_propagate, gaussian::gouy_phase_hermite_gauss_u, gaussian::gouy_phase_hermite_gauss_propagate, args(rayleigh_range: M1, z: M1), ints(m: u32, n: u32), call[S S], names["rayleigh_range", "z"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("Laguerre-Gauss Gouy phase with measured inputs; orders are exact.", rm_paraxial_gouy_phase_laguerre_gauss_f32_u, rm_paraxial_gouy_phase_laguerre_gauss_f32_propagate, gaussian::gouy_phase_laguerre_gauss_u, gaussian::gouy_phase_laguerre_gauss_propagate, args(rayleigh_range: M1, z: M1), ints(p: u32, l: i32), call[S S], names["rayleigh_range", "z"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("Output waist with measured inputs.", rm_paraxial_waist_after_system_f32_u, rm_paraxial_waist_after_system_f32_propagate, beam::waist_after_system_u, beam::waist_after_system_propagate, args(m: Rec<4>, waist: Rec<2>, wavelength: M1, index_in: M1, index_out: M1), ints(), call[A4 S S S S S], names["m.a", "m.b", "m.c", "m.d", "waist_radius", "waist_position", "wavelength", "index_in", "index_out"], n 9, m 2, outs(out: 2), adapt fields(radius, position));
measured_export!("Mode matching distances with measured inputs.", rm_paraxial_mode_matching_distances_f32_u, rm_paraxial_mode_matching_distances_f32_propagate, beam::mode_matching_distances_u, beam::mode_matching_distances_propagate, args(waist_in: M1, waist_out: M1, focal_length: M1, wavelength: M1, index: M1), ints(), call[S S S S S], names["waist_in", "waist_out", "focal_length", "wavelength", "index"], n 5, m 2, outs(out_distance_in: 1, out_distance_out: 1), adapt fields(distance_in, distance_out));
measured_export!("System image with measured inputs.", rm_paraxial_system_image_f32_u, rm_paraxial_system_image_f32_propagate, cardinal::system_image_u, cardinal::system_image_propagate, args(m: Rec<4>, object_distance: M1), ints(), call[A4 S], names["m.a", "m.b", "m.c", "m.d", "object_distance"], n 5, m 2, outs(out: 2), adapt fields(distance, magnification));
measured_export!("Cardinal points with measured inputs.", rm_paraxial_cardinal_points_f32_u, rm_paraxial_cardinal_points_f32_propagate, cardinal::cardinal_points_u, cardinal::cardinal_points_propagate, args(m: Rec<4>, index_in: M1, index_out: M1), ints(), call[A4 S S], names["m.a", "m.b", "m.c", "m.d", "index_in", "index_out"], n 6, m 7, outs(out: 7), adapt fields(power, front_focal_point, back_focal_point, front_principal_point, back_principal_point, front_nodal_point, back_nodal_point));
measured_export!("Matrix from cardinal points with measured inputs.", rm_paraxial_matrix_from_cardinal_f32_u, rm_paraxial_matrix_from_cardinal_f32_propagate, cardinal::matrix_from_cardinal_u, cardinal::matrix_from_cardinal_propagate, args(power: M1, front_principal_point: M1, back_principal_point: M1, index_in: M1, index_out: M1), ints(), call[S S S S S], names["power", "front_principal_point", "back_principal_point", "index_in", "index_out"], n 5, m 4, outs(out: 4), adapt fields(a, b, c, d));
measured_export!("Cavity g parameter with measured inputs.", rm_paraxial_g_parameter_f32_u, rm_paraxial_g_parameter_f32_propagate, cavity::g_parameter_u, cavity::g_parameter_propagate, args(length: M1, curvature: M1), ints(), call[S S], names["length", "curvature"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("One-pass cavity Gouy phase with measured inputs.", rm_paraxial_gouy_phase_one_pass_f32_u, rm_paraxial_gouy_phase_one_pass_f32_propagate, cavity::gouy_phase_one_pass_u, cavity::gouy_phase_one_pass_propagate, args(length: M1, curvature_1: M1, curvature_2: M1), ints(), call[S S S], names["length", "curvature_1", "curvature_2"], n 3, m 1, outs(out: 1), adapt one);
measured_export!("Cavity waist with measured inputs.", rm_paraxial_cavity_waist_f32_u, rm_paraxial_cavity_waist_f32_propagate, cavity::cavity_waist_u, cavity::cavity_waist_propagate, args(length: M1, curvature_1: M1, curvature_2: M1, wavelength: M1), ints(), call[S S S S], names["length", "curvature_1", "curvature_2", "wavelength"], n 4, m 2, outs(out: 2), adapt fields(radius, position));
measured_export!("Mirror spot radii with measured inputs.", rm_paraxial_mirror_spot_radii_f32_u, rm_paraxial_mirror_spot_radii_f32_propagate, cavity::mirror_spot_radii_u, cavity::mirror_spot_radii_propagate, args(length: M1, curvature_1: M1, curvature_2: M1, wavelength: M1), ints(), call[S S S S], names["length", "curvature_1", "curvature_2", "wavelength"], n 4, m 2, outs(out_mirror_1: 1, out_mirror_2: 1), adapt fields(spot_1, spot_2));
measured_export!("Thick lens matrix with measured inputs.", rm_paraxial_thick_lens_matrix_f32_u, rm_paraxial_thick_lens_matrix_f32_propagate, lens::thick_lens_matrix_u, lens::thick_lens_matrix_propagate, args(curvature_1: M1, curvature_2: M1, thickness: M1, lens_index: M1, medium_index: M1), ints(), call[S S S S S], names["curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"], n 5, m 4, outs(out: 4), adapt arr);
measured_export!("Thick lens focal length with measured inputs.", rm_paraxial_thick_lens_focal_length_f32_u, rm_paraxial_thick_lens_focal_length_f32_propagate, lens::thick_lens_focal_length_u, lens::thick_lens_focal_length_propagate, args(curvature_1: M1, curvature_2: M1, thickness: M1, lens_index: M1, medium_index: M1), ints(), call[S S S S S], names["curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"], n 5, m 1, outs(out: 1), adapt one);
measured_export!("Thin lens image with measured inputs.", rm_paraxial_thin_lens_image_f32_u, rm_paraxial_thin_lens_image_f32_propagate, lens::thin_lens_image_u, lens::thin_lens_image_propagate, args(focal_length: M1, object_distance: M1), ints(), call[S S], names["focal_length", "object_distance"], n 2, m 2, outs(out: 2), adapt arr);
measured_export!("Abbe number with measured inputs.", rm_paraxial_abbe_number_f32_u, rm_paraxial_abbe_number_f32_propagate, lens::abbe_number_u, lens::abbe_number_propagate, args(index_d: M1, index_f: M1, index_c: M1), ints(), call[S S S], names["index_d", "index_f", "index_c"], n 3, m 1, outs(out: 1), adapt one);
measured_export!("Partial dispersion with measured inputs.", rm_paraxial_partial_dispersion_f32_u, rm_paraxial_partial_dispersion_f32_propagate, lens::partial_dispersion_u, lens::partial_dispersion_propagate, args(index_short: M1, index_long: M1, index_f: M1, index_c: M1), ints(), call[S S S S], names["index_short", "index_long", "index_f", "index_c"], n 4, m 1, outs(out: 1), adapt one);
measured_export!("Axial colour with measured inputs.", rm_paraxial_axial_colour_f32_u, rm_paraxial_axial_colour_f32_propagate, lens::axial_colour_u, lens::axial_colour_propagate, args(focal_length: M1, abbe: M1), ints(), call[S S], names["focal_length", "abbe"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("Achromat powers with measured inputs.", rm_paraxial_achromat_powers_f32_u, rm_paraxial_achromat_powers_f32_propagate, lens::achromat_powers_u, lens::achromat_powers_propagate, args(power: M1, abbe_1: M1, abbe_2: M1), ints(), call[S S S], names["power", "abbe_1", "abbe_2"], n 3, m 2, outs(out_power_1: 1, out_power_2: 1), adapt arr);
measured_export!("Secondary spectrum with measured inputs.", rm_paraxial_secondary_spectrum_f32_u, rm_paraxial_secondary_spectrum_f32_propagate, lens::secondary_spectrum_u, lens::secondary_spectrum_propagate, args(focal_length: M1, partial_1: M1, abbe_1: M1, partial_2: M1, abbe_2: M1), ints(), call[S S S S S], names["focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"], n 5, m 1, outs(out: 1), adapt one);
measured_export!("Surface Seidel sums with measured inputs.", rm_paraxial_surface_seidel_f32_u, rm_paraxial_surface_seidel_f32_propagate, seidel::surface_seidel_u, seidel::surface_seidel_propagate, args(curvature: M1, index_before: M1, index_after: M1, marginal: Rec<2>, chief: Rec<2>), ints(), call[S S S S S S S], names["curvature", "index_before", "index_after", "marginal_height", "marginal_slope", "chief_height", "chief_slope"], n 7, m 5, outs(out: 5), adapt arr);
measured_export!("Stop-shifted Seidel sums with measured inputs.", rm_paraxial_stop_shift_seidel_f32_u, rm_paraxial_stop_shift_seidel_f32_propagate, seidel::stop_shift_seidel_u, seidel::stop_shift_seidel_propagate, args(sums: Rec<5>, e: M1), ints(), call[S S S S S S], names["spherical", "coma", "astigmatism", "petzval", "distortion", "e"], n 6, m 5, outs(out: 5), adapt arr);
measured_export!("Thin lens Seidel sums with measured inputs.", rm_paraxial_thin_lens_seidel_f32_u, rm_paraxial_thin_lens_seidel_f32_propagate, seidel::thin_lens_seidel_u, seidel::thin_lens_seidel_propagate, args(power: M1, lens_index: M1, shape: M1, position: M1, height: M1, lagrange: M1), ints(), call[S S S S S S], names["power", "lens_index", "shape", "position", "height", "lagrange"], n 6, m 5, outs(out: 5), adapt arr);
measured_export!("Best-form shape with measured inputs.", rm_paraxial_best_form_shape_f32_u, rm_paraxial_best_form_shape_f32_propagate, seidel::best_form_shape_u, seidel::best_form_shape_propagate, args(lens_index: M1, position: M1), ints(), call[S S], names["lens_index", "position"], n 2, m 1, outs(out: 1), adapt one);
measured_export!("Compose matrices with measured elements.", rm_paraxial_compose_f32_u, rm_paraxial_compose_f32_propagate, matrix::compose_u, matrix::compose_propagate, args(second: Rec<4>, first: Rec<4>), ints(), call[M4 M4], names["second.a", "second.b", "second.c", "second.d", "first.a", "first.b", "first.c", "first.d"], n 8, m 4, outs(out: 4), adapt arr);
measured_export!("Trace a ray with measured matrix and ray.", rm_paraxial_trace_ray_f32_u, rm_paraxial_trace_ray_f32_propagate, matrix::trace_ray_u, matrix::trace_ray_propagate, args(m: Rec<4>, ray: Rec<2>), ints(), call[M4 R2], names["m.a", "m.b", "m.c", "m.d", "ray.height", "ray.slope"], n 6, m 2, outs(out: 2), adapt arr);
measured_export!("Determinant of a ray matrix with measured elements.", rm_paraxial_determinant_f32_u, rm_paraxial_determinant_f32_propagate, matrix::determinant_u, matrix::determinant_propagate, args(m: Rec<4>), ints(), call[M4], names["m.a", "m.b", "m.c", "m.d"], n 4, m 1, outs(out: 1), adapt one);
measured_export!("Matrix power with measured elements; the power is exact.", rm_paraxial_matrix_power_f32_u, rm_paraxial_matrix_power_f32_propagate, matrix::matrix_power_u, matrix::matrix_power_propagate, args(m: Rec<4>), ints(n: u32), call[M4], names["m.a", "m.b", "m.c", "m.d"], n 4, m 4, outs(out: 4), adapt arr);
measured_export!("Transform q with measured matrix and q.", rm_paraxial_transform_q_f32_u, rm_paraxial_transform_q_f32_propagate, beam::transform_q_u, beam::transform_q_propagate, args(m: Rec<4>, q: Rec<2>), ints(), call[M4 C2], names["m.a", "m.b", "m.c", "m.d", "q.re", "q.im"], n 6, m 2, outs(out: 2), adapt arr);
measured_export!("Mode overlap with measured q parameters.", rm_paraxial_mode_overlap_f32_u, rm_paraxial_mode_overlap_f32_propagate, beam::mode_overlap_u, beam::mode_overlap_propagate, args(q1: Rec<2>, q2: Rec<2>), ints(), call[C2 C2], names["q1.re", "q1.im", "q2.re", "q2.im"], n 4, m 1, outs(out: 1), adapt one);
measured_export!("Round-trip q with measured matrix.", rm_paraxial_round_trip_q_f32_u, rm_paraxial_round_trip_q_f32_propagate, cavity::round_trip_q_u, cavity::round_trip_q_propagate, args(m: Rec<4>), ints(), call[M4], names["m.a", "m.b", "m.c", "m.d"], n 4, m 2, outs(out: 2), adapt arr);
measured_export!("Round-trip Gouy phase with measured matrix.", rm_paraxial_round_trip_gouy_f32_u, rm_paraxial_round_trip_gouy_f32_propagate, cavity::round_trip_gouy_u, cavity::round_trip_gouy_propagate, args(m: Rec<4>), ints(), call[M4], names["m.a", "m.b", "m.c", "m.d"], n 4, m 1, outs(out: 1), adapt one);
measured_export!("Round-trip stability with measured matrix.", rm_paraxial_round_trip_stability_f32_u, rm_paraxial_round_trip_stability_f32_propagate, cavity::round_trip_stability_u, cavity::round_trip_stability_propagate, args(m: Rec<4>), ints(), call[M4], names["m.a", "m.b", "m.c", "m.d"], n 4, m 1, outs(out: 1), adapt one);
