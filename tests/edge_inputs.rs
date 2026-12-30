//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
// not here: error_kind: reads an error and gives a code, no number argument
// not here: error_kind_name: gives a text from a code, no number argument
// not here: note_text: gives a text, no number argument
// not here: version: gives a text, no argument

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_paraxial::batch::{divergence_half_angle_batch, rayleigh_range_batch};
use ricemath_paraxial::lens::{
    abbe_number, achromat_powers, axial_colour, partial_dispersion, secondary_spectrum,
    thick_lens_focal_length, thick_lens_matrix, thin_lens_image,
};
use ricemath_paraxial::matrix::{
    compose, curved_interface, curved_mirror, determinant, grin_medium, matrix_power, propagation,
    real_refract, real_transfer, system_matrix, thin_lens, trace_ray,
};
use ricemath_paraxial::modes::{
    elliptical_gauss_amplitude, hermite_gauss_amplitude, hermite_gauss_intensity,
    laguerre_gauss_amplitude, laguerre_gauss_intensity,
};
use ricemath_paraxial::seidel::{
    best_form_shape, stop_shift_seidel, surface_seidel, system_seidel, thin_lens_seidel,
};
use ricemath_paraxial::{
    Complex, Ray, RayMatrix, SeidelSums, Waist, beam::*, cardinal::*, cavity::*, gaussian::*,
};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers of an unsigned argument: 0, a good value and the largest.
const UNSIGNED: [u32; 3] = [0, 1, u32::MAX];
/// Whole numbers of a signed argument: 0, -1, a good value, the smallest and the largest.
const SIGNED: [i32; 5] = [0, -1, 1, i32::MIN, i32::MAX];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    sweep_open(name, good, call);
}

/// The same sweep, but the good input may fail (a whole-number argument is at its limit).
fn sweep_open<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! open_sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_open(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A good matrix of determinant 1 and a power.
fn m(a: f64, b: f64, c: f64, d: f64) -> RayMatrix<f64> {
    RayMatrix::new(a, b, c, d)
}

#[test]
fn gaussian_beams() {
    sweeps! {
        rayleigh_range(a = 1e-3, b = 1e-6, c = 1.0) => rayleigh_range(a, b, c);
        beam_radius(a = 1e-3, b = 1.0, c = 0.5) => beam_radius(a, b, c);
        wavefront_curvature(a = 1.0, b = 0.5) => wavefront_curvature(a, b);
        gouy_phase(a = 1.0, b = 0.5) => gouy_phase(a, b);
        divergence_half_angle(a = 1e-3, b = 1e-6, c = 1.0) => divergence_half_angle(a, b, c);
        waist_from_beam(a = 1e-3, b = 2.0, c = 1e-6, d = 1.0) => waist_from_beam(a, b, c, d);
        rayleigh_range_m2(a = 1e-3, b = 1e-6, c = 1.0, d = 1.5) => rayleigh_range_m2(a, b, c, d);
        divergence_half_angle_m2(a = 1e-3, b = 1e-6, c = 1.0, d = 1.5)
            => divergence_half_angle_m2(a, b, c, d);
    }
    for p in UNSIGNED {
        for n in UNSIGNED {
            open_sweeps! {
                gouy_phase_hermite_gauss(a = 1.0, b = 0.5) => gouy_phase_hermite_gauss(a, b, p, n);
            }
        }
        for l in SIGNED {
            open_sweeps! {
                gouy_phase_laguerre_gauss(a = 1.0, b = 0.5) => gouy_phase_laguerre_gauss(a, b, p, l);
            }
        }
    }
}

#[test]
fn beams_and_cavities() {
    sweeps! {
        transform_q(a = 1.0, b = 0.1, c = -1.0, d = 0.9, re = 0.1, im = 1.0)
            => transform_q(m(a, b, c, d), Complex::new(re, im));
        waist_after_system(a = 1.0, b = 0.1, c = -1.0, d = 0.9, r = 1e-3, p = 0.1, w = 1e-6, i = 1.0, o = 1.0)
            => waist_after_system(m(a, b, c, d), Waist::new(r, p), w, i, o);
        mode_overlap(a = 0.1, b = 1.0, c = 0.2, d = 1.5)
            => mode_overlap(Complex::new(a, b), Complex::new(c, d));
        mode_matching_distances(a = 1e-3, b = 2e-3, c = 10.0, d = 1e-6, e = 1.0)
            => mode_matching_distances(a, b, c, d, e);
        g_parameter(a = 1.0, b = 0.5) => g_parameter(a, b);
        cavity_waist(a = 1.0, b = 0.5, c = 0.5, d = 1e-6) => cavity_waist(a, b, c, d);
        mirror_spot_radii(a = 1.0, b = 0.5, c = 0.5, d = 1e-6) => mirror_spot_radii(a, b, c, d);
        gouy_phase_one_pass(a = 1.0, b = 0.5, c = 0.5) => gouy_phase_one_pass(a, b, c);
        round_trip_stability(a = 0.5, b = 1.0, c = -0.5, d = 1.0) => round_trip_stability(m(a, b, c, d));
        round_trip_q(a = 0.5, b = 1.0, c = -0.5, d = 1.0) => round_trip_q(m(a, b, c, d));
        round_trip_gouy(a = 0.5, b = 1.0, c = -0.5, d = 1.0) => round_trip_gouy(m(a, b, c, d));
    }
}

#[test]
fn cardinal_and_lenses() {
    sweeps! {
        cardinal_points(a = 1.0, b = 0.1, c = -1.0, d = 0.9, i = 1.0, o = 1.0)
            => cardinal_points(m(a, b, c, d), i, o);
        system_image(a = 1.0, b = 0.1, c = -1.0, d = 0.9, s = 0.5)
            => system_image(m(a, b, c, d), s);
        matrix_from_cardinal(a = 2.0, b = 0.1, c = 0.2, i = 1.0, o = 1.0)
            => matrix_from_cardinal(a, b, c, i, o);
        thick_lens_matrix(a = 2.0, b = -2.0, c = 0.01, d = 1.5, e = 1.0)
            => thick_lens_matrix(a, b, c, d, e);
        thick_lens_focal_length(a = 2.0, b = -2.0, c = 0.01, d = 1.5, e = 1.0)
            => thick_lens_focal_length(a, b, c, d, e);
        thin_lens_image(a = 0.1, b = 0.3) => thin_lens_image(a, b);
        abbe_number(a = 1.5, b = 1.51, c = 1.49) => abbe_number(a, b, c);
        partial_dispersion(a = 1.5, b = 1.52, c = 1.51, d = 1.49) => partial_dispersion(a, b, c, d);
        axial_colour(a = 0.1, b = 60.0) => axial_colour(a, b);
        achromat_powers(a = 10.0, b = 60.0, c = 30.0) => achromat_powers(a, b, c);
        secondary_spectrum(a = 0.1, b = 0.5, c = 60.0, d = 0.6, e = 30.0)
            => secondary_spectrum(a, b, c, d, e);
    }
}

#[test]
fn matrices_and_rays() {
    sweeps! {
        propagation(a = 0.1) => propagation(a);
        thin_lens(a = 0.1) => thin_lens(a);
        curved_mirror(a = 2.0) => curved_mirror(a);
        curved_interface(a = 2.0, b = 1.0, c = 1.5) => curved_interface(a, b, c);
        compose(a = 1.0, b = 0.1, c = -1.0, d = 0.9, e = 1.0, f = 0.2, g = 0.0, h = 1.0)
            => compose(m(a, b, c, d), m(e, f, g, h));
        grin_medium(a = 0.1, b = 4.0) => grin_medium(a, b);
        system_matrix(a = 1.0, b = 0.1, c = -1.0, d = 0.9, e = 1.0, f = 0.2, g = 0.0, h = 1.0)
            => system_matrix(&[m(a, b, c, d), m(e, f, g, h)]);
        trace_ray(a = 1.0, b = 0.1, c = -1.0, d = 0.9, h = 1e-3, s = 0.01)
            => trace_ray(m(a, b, c, d), Ray::new(h, s));
        real_refract(a = 2.0, b = 1.0, c = 1.5, h = 1e-3, s = 0.01)
            => real_refract(a, b, c, Ray::new(h, s));
        real_transfer(a = 0.1, h = 1e-3, s = 0.01) => real_transfer(a, Ray::new(h, s));
        determinant(a = 1.0, b = 0.1, c = -1.0, d = 0.9) => determinant(m(a, b, c, d));
    }
    for n in UNSIGNED {
        open_sweeps! {
            matrix_power(a = 1.0, b = 0.1, c = -1.0, d = 0.9) => matrix_power(m(a, b, c, d), n);
        }
    }
}

#[test]
fn seidel_sums() {
    sweeps! {
        surface_seidel(a = 2.0, b = 1.0, c = 1.5, h = 1e-2, s = 2e-2, g = 2e-2, t = 1e-2)
            => surface_seidel(a, b, c, Ray::new(h, s), Ray::new(g, t));
        system_seidel(a = 0.1, b = -0.1, c = 1.0, d = 1.5, e = 1.0, f = 0.1, h = 1e-2, s = 2e-2, g = 2e-2, t = 1e-2)
            => system_seidel(&[a, b], &[c, d, e], &[f], Ray::new(h, s), Ray::new(g, t));
        stop_shift_seidel(a = 1.0, b = 2.0, c = 3.0, d = 4.0, e = 5.0, f = 0.1)
            => stop_shift_seidel(SeidelSums { spherical: a, coma: b, astigmatism: c, petzval: d, distortion: e }, f);
        thin_lens_seidel(a = 10.0, b = 1.5, c = 0.5, d = 0.1, e = 1e-2, f = 1e-3)
            => thin_lens_seidel(a, b, c, d, e, f);
        best_form_shape(a = 1.5, b = 0.1) => best_form_shape(a, b);
    }
}

#[test]
fn modes() {
    for l in UNSIGNED {
        for k in UNSIGNED {
            open_sweeps! {
                hermite_gauss_amplitude(x = 1e-4, y = 1e-4, z = 0.1, w = 1e-3, v = 1e-6, i = 1.0)
                    => hermite_gauss_amplitude(l, k, x, y, z, w, v, i);
                hermite_gauss_intensity(x = 1e-4, y = 1e-4, z = 0.1, w = 1e-3, v = 1e-6, i = 1.0)
                    => hermite_gauss_intensity(l, k, x, y, z, w, v, i);
            }
        }
        for n in SIGNED {
            open_sweeps! {
                laguerre_gauss_amplitude(x = 1e-4, y = 0.5, z = 0.1, w = 1e-3, v = 1e-6, i = 1.0)
                    => laguerre_gauss_amplitude(l, n, x, y, z, w, v, i);
                laguerre_gauss_intensity(x = 1e-4, y = 0.5, z = 0.1, w = 1e-3, v = 1e-6, i = 1.0)
                    => laguerre_gauss_intensity(l, n, x, y, z, w, v, i);
            }
        }
    }
    sweeps! {
        elliptical_gauss_amplitude(a = 1e-4, b = 1e-4, c = 0.1, d = 1e-3, e = 2e-3, f = 0.4, g = 0.5, h = 1e-6, i = 1.0)
            => elliptical_gauss_amplitude(a, b, c, d, e, f, g, h, i);
    }
}

#[test]
fn batch_functions() {
    sweeps! {
        rayleigh_range_batch(a = 1e-3, b = 1e-6, c = 1.0) => {
            let mut out = [Ok(0.0); 1];
            rayleigh_range_batch(&[a], &[b], &[c], &mut out).map_err(|_| ())?;
            out[0].map(|v| [v]).map_err(|_| ())
        };
        divergence_half_angle_batch(a = 1e-3, b = 1e-6, c = 1.0) => {
            let mut out = [Ok(0.0); 1];
            divergence_half_angle_batch(&[a], &[b], &[c], &mut out).map_err(|_| ())?;
            out[0].map(|v| [v]).map_err(|_| ())
        };
    }
    // `batch_kernel` has no number argument and gives a text; it is only listed here.
    let _ = ricemath_paraxial::batch_kernel();
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length() {
    let ray = Ray::new(1e-2, 2e-2);
    let mut out = [Ok(0.0_f64); 2];
    assert!(rayleigh_range_batch(&[], &[], &[], &mut out).is_err());
    assert!(rayleigh_range_batch(&[1e-3], &[1e-6, 1e-6], &[1.0], &mut out).is_err());
    assert!(divergence_half_angle_batch(&[1e-3; 3], &[1e-6; 3], &[1.0; 3], &mut out).is_err());
    assert!(divergence_half_angle_batch::<f64>(&[], &[], &[], &mut []).is_ok());
    let matrices: [RayMatrix<f64>; 0] = [];
    assert_eq!(system_matrix(&matrices), Ok(RayMatrix::identity()));
    run("system_matrix", &[], || {
        system_matrix(&[m(f64::NAN, 0.0, 0.0, 1.0)])
    });
    for (c, n, g) in [
        (&[][..], &[][..], &[][..]),
        (&[0.1][..], &[1.0][..], &[][..]),
        (&[0.1, 0.1][..], &[1.0, 1.5, 1.0][..], &[][..]),
        (&[0.1, 0.1][..], &[1.0, 1.5, 1.0][..], &[0.1, 0.1][..]),
        (&[0.1][..], &[1.0, 1.5, 1.0][..], &[][..]),
        (&[][..], &[1.0][..], &[0.1][..]),
    ] {
        run("system_seidel", &[], || system_seidel(c, n, g, ray, ray));
    }
    assert!(system_seidel(&[0.1], &[1.0], &[], ray, ray).is_err());
    assert!(system_seidel(&[0.1, 0.1], &[1.0, 1.5, 1.0], &[], ray, ray).is_err());
    assert!(system_seidel(&[], &[1.0], &[], ray, ray).is_ok());
}

// not here: identity: RayMatrix::identity has no argument
