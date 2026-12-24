//! Measured-input calls of the WebAssembly module: the shared calculation behind the
//! `{ value, stdDev }` records of the JavaScript wrapper.
//!
//! The call takes the real inputs in plain order (integer arguments last, exact), one standard
//! deviation for each, and runs the `_propagate` call of the core with independent inputs. The
//! result list holds `value, std_dev` for each output in output order, then the gradient rows
//! (output by input). The note list holds one line for each output: empty, `near_limit:<input>`
//! or `unavailable:<reason>`.
use super::{Fault, MAX_VALUES, Reader};
use core::marker::PhantomData;
use ricemath_paraxial::uncertain::{Field, Propagated, Unavailable, UncertainError};
use ricemath_paraxial::{Float, beam, cardinal, cavity, gaussian, lens, matrix, seidel};
use ricemath_paraxial_capi::{Fault as CoreFault, fault_of};

const BAD_STD: &str = "std_dev must be finite and not negative";

fn arr<T: Float, const N: usize>(v: &[f64]) -> [T; N] {
    core::array::from_fn(|k| T::from_f64(v.get(k).copied().unwrap_or(0.0)))
}

fn pf<T: Float, const N: usize>(f: Result<Propagated<T, N>, Unavailable>) -> (Field<T>, [T; N]) {
    match f {
        Ok(p) => (Ok(p.output), p.gradient),
        Err(u) => (Err(u), [T::from_f64(f64::NAN); N]),
    }
}

fn merge<T: Float, const N: usize, const M: usize>(rows: [(Field<T>, [T; N]); M]) -> ([Field<T>; M], [[T; N]; M]) {
    let mut fields = [Err(Unavailable { reason: "" }); M];
    let mut grads = [[T::from_f64(0.0); N]; M];
    for ((f, g), (a, b)) in fields.iter_mut().zip(grads.iter_mut()).zip(rows) { *f = a; *g = b; }
    (fields, grads)
}

fn fault_u(e: UncertainError) -> Fault {
    Fault::Core(match e {
        UncertainError::BadStdDev { input } => CoreFault::new(1, input, BAD_STD),
        UncertainError::BadCorrelation { reason } => CoreFault::new(1, "corr", reason),
        UncertainError::Unavailable(u) => CoreFault::new(2, "", u.reason),
        UncertainError::Plain(p) => fault_of(&p, &[]),
        _ => CoreFault::new(5, "", "unknown uncertain error"),
    })
}

fn emit<T: Float, const N: usize, const M: usize>(fields: [Field<T>; M], grad: [[T; N]; M], out: &mut Vec<f64>, notes: &mut Vec<u8>) {
    for f in &fields {
        match f {
            Ok(u) => {
                out.push(u.value.to_f64());
                out.push(u.std_dev.to_f64());
                if let Some(w) = u.warning { notes.extend_from_slice(b"near_limit:"); notes.extend_from_slice(w.input.as_bytes()); }
            }
            Err(e) => {
                out.push(f64::NAN);
                out.push(f64::NAN);
                notes.extend_from_slice(b"unavailable:");
                notes.extend_from_slice(e.reason.as_bytes());
            }
        }
        notes.push(b'\n');
    }
    for row in &grad { out.extend(row.iter().map(|g| g.to_f64())); }
}

macro_rules! adapt {
    (one, $r:expr) => {{ let r = $r; ([Ok(r.output)], [r.gradient]) }};
    (arr, $r:expr) => {{ let r = $r; (r.outputs, r.gradient) }};
    (fields($($f:ident),+), $r:expr) => {{ let r = $r; merge([$(pf(r.$f)),+]) }};
}

macro_rules! arms {
    ($function:ident, $args:ident, $stds:ident, $out:ident, $notes:ident, $T:ident;
     $($n:literal => $N:literal, $adapt:tt, |$x:ident, $s:ident, $r:ident| $call:expr;)*) => {
        match $function {
            $($n => {
                if $args.len() < $N { return Err(Fault::BadCall("wrong argument count")); }
                let mut reader = Reader::<$T> { values: $args, next: $N, bad: false, kind: PhantomData };
                let $r = &mut reader;
                let $x: [$T; $N] = arr(&$args[..$N]);
                let $s: [$T; $N] = arr(&$stds[..$N]);
                let result = $call;
                if reader.bad || reader.next != $args.len() { return Err(Fault::BadCall("wrong argument count")); }
                let (fields, grad) = adapt!($adapt, result.map_err(fault_u)?);
                emit(fields, grad, $out, $notes);
                Ok(())
            })*
            _ => Err(Fault::BadCall("unknown function number")),
        }
    };
}

/// Call function `function` with measured inputs: `args` are the nominal values and `stds` the
/// standard deviations (same length; the deviation of an integer argument is ignored).
///
/// # Errors
/// `Fault::BadCall` for a wrong count or an unknown number, `Fault::Core` for a bad deviation
/// or an error of the core function, or for the loss of every output.
pub fn call_u<T: Float>(function: u32, args: &[f64], stds: &[f64], out: &mut Vec<f64>, notes: &mut Vec<u8>) -> Result<(), Fault> {
    out.clear();
    notes.clear();
    let result = run::<T>(function, args, stds, out, notes);
    if result.is_err() { out.clear(); notes.clear(); }
    result
}

fn run<T: Float>(function: u32, args: &[f64], stds: &[f64], out: &mut Vec<f64>, notes: &mut Vec<u8>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES || args.len() != stds.len() { return Err(Fault::BadCall("wrong argument count")); }
    if stds.iter().any(|s| !(s.is_finite() && *s >= 0.0)) { return Err(Fault::Core(CoreFault::new(1, "std_dev", BAD_STD))); }
    arms! { function, args, stds, out, notes, T;
        0 => 1, arr, |x, s, _r| matrix::propagation_propagate(x, s, None);
        1 => 1, arr, |x, s, _r| matrix::thin_lens_propagate(x, s, None);
        2 => 1, arr, |x, s, _r| matrix::curved_mirror_propagate(x, s, None);
        3 => 3, arr, |x, s, _r| matrix::curved_interface_propagate(x, s, None);
        4 => 8, arr, |x, s, _r| matrix::compose_propagate(x, s, None);
        5 => 6, arr, |x, s, _r| matrix::trace_ray_propagate(x, s, None);
        6 => 4, one, |x, s, _r| matrix::determinant_propagate(x, s, None);
        7 => 3, one, |x, s, _r| gaussian::rayleigh_range_propagate(x, s, None);
        8 => 3, one, |x, s, _r| gaussian::beam_radius_propagate(x, s, None);
        9 => 2, one, |x, s, _r| gaussian::wavefront_curvature_propagate(x, s, None);
        10 => 2, one, |x, s, _r| gaussian::gouy_phase_propagate(x, s, None);
        11 => 3, one, |x, s, _r| gaussian::divergence_half_angle_propagate(x, s, None);
        12 => 4, arr, |x, s, _r| gaussian::waist_from_beam_propagate(x, s, None);
        13 => 6, arr, |x, s, _r| beam::transform_q_propagate(x, s, None);
        14 => 9, fields(radius, position), |x, s, _r| beam::waist_after_system_propagate(x, s, None);
        15 => 2, one, |x, s, _r| cavity::g_parameter_propagate(x, s, None);
        16 => 4, fields(radius, position), |x, s, _r| cavity::cavity_waist_propagate(x, s, None);
        17 => 3, one, |x, s, _r| cavity::gouy_phase_one_pass_propagate(x, s, None);
        18 => 5, arr, |x, s, _r| lens::thick_lens_matrix_propagate(x, s, None);
        19 => 5, one, |x, s, _r| lens::thick_lens_focal_length_propagate(x, s, None);
        20 => 2, arr, |x, s, _r| lens::thin_lens_image_propagate(x, s, None);
        21 => 6, fields(power, front_focal_point, back_focal_point, front_principal_point, back_principal_point, front_nodal_point, back_nodal_point), |x, s, _r| cardinal::cardinal_points_propagate(x, s, None);
        22 => 7, arr, |x, s, _r| seidel::surface_seidel_propagate(x, s, None);
        23 => 4, fields(spot_1, spot_2), |x, s, _r| cavity::mirror_spot_radii_propagate(x, s, None);
        25 => 4, one, |x, s, _r| beam::mode_overlap_propagate(x, s, None);
        26 => 5, fields(distance_in, distance_out), |x, s, _r| beam::mode_matching_distances_propagate(x, s, None);
        27 => 5, fields(distance, magnification), |x, s, _r| cardinal::system_image_propagate(x, s, None);
        28 => 5, fields(a, b, c, d), |x, s, _r| cardinal::matrix_from_cardinal_propagate(x, s, None);
        29 => 4, one, |x, s, _r| cavity::round_trip_stability_propagate(x, s, None);
        30 => 4, arr, |x, s, _r| cavity::round_trip_q_propagate(x, s, None);
        31 => 4, one, |x, s, _r| cavity::round_trip_gouy_propagate(x, s, None);
        32 => 4, one, |x, s, _r| gaussian::rayleigh_range_m2_propagate(x, s, None);
        33 => 4, one, |x, s, _r| gaussian::divergence_half_angle_m2_propagate(x, s, None);
        34 => 2, one, |x, s, r| gaussian::gouy_phase_hermite_gauss_propagate(x, s, None, r.unsigned(), r.unsigned());
        35 => 2, one, |x, s, r| gaussian::gouy_phase_laguerre_gauss_propagate(x, s, None, r.unsigned(), r.signed());
        36 => 3, one, |x, s, _r| lens::abbe_number_propagate(x, s, None);
        37 => 4, one, |x, s, _r| lens::partial_dispersion_propagate(x, s, None);
        38 => 2, one, |x, s, _r| lens::axial_colour_propagate(x, s, None);
        39 => 3, arr, |x, s, _r| lens::achromat_powers_propagate(x, s, None);
        40 => 5, one, |x, s, _r| lens::secondary_spectrum_propagate(x, s, None);
        41 => 2, arr, |x, s, _r| matrix::grin_medium_propagate(x, s, None);
        42 => 4, arr, |x, s, r| matrix::matrix_power_propagate(x, s, None, r.unsigned());
        43 => 5, arr, |x, s, _r| matrix::real_refract_propagate(x, s, None);
        44 => 3, arr, |x, s, _r| matrix::real_transfer_propagate(x, s, None);
        46 => 6, arr, |x, s, _r| seidel::stop_shift_seidel_propagate(x, s, None);
        47 => 6, arr, |x, s, _r| seidel::thin_lens_seidel_propagate(x, s, None);
        48 => 2, one, |x, s, _r| seidel::best_form_shape_propagate(x, s, None);
    }
}
