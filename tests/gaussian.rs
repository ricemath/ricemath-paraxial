//! Gaussian beam fixture replays and independent propagation properties.

#[cfg(test)]
mod common;

use ricemath_paraxial::gaussian::{
    beam_radius, divergence_half_angle, gouy_phase, rayleigh_range, waist_from_beam,
    wavefront_curvature,
};
use ricemath_paraxial::{Error, Float};

fn replay<T: Float>(counts: [(usize, usize); 6]) {
    let r = common::replay::<T, _>("rayleigh_range", |_, a| rayleigh_range(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), counts[0]);
    let r = common::replay::<T, _>("beam_radius", |_, a| beam_radius(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), counts[1]);
    let r = common::replay::<T, _>("wavefront_curvature", |_, a| {
        wavefront_curvature(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), counts[2]);
    let r = common::replay::<T, _>("gouy_phase", |_, a| gouy_phase(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), counts[3]);
    let r = common::replay::<T, _>("divergence_half_angle", |_, a| {
        divergence_half_angle(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), counts[4]);
    let r = common::replay::<T, _>("waist_from_beam", |v, a| {
        waist_from_beam(a[0], a[1], a[2], a[3])
            .map(|w| common::field(v, &[("radius", w.radius), ("position", w.position)]))
    });
    assert_eq!((r.rows, r.error_rows), counts[5]);
}

#[test]
fn replay_f64() {
    replay::<f64>([(38, 12), (28, 10), (29, 6), (29, 6), (38, 12), (138, 14)]);
}

#[test]
fn replay_f32() {
    replay::<f32>([(38, 13), (28, 10), (27, 6), (28, 6), (38, 12), (137, 15)]);
}

#[test]
fn radius_at_rayleigh_range() {
    let w0 = 0.001_f64;
    assert!(common::close(
        beam_radius(w0, 1.5, 1.5).unwrap(),
        2.0_f64.sqrt() * w0,
        4.0
    ));
}

#[test]
fn curvature_is_odd_and_peaks_at_rayleigh_range() {
    let zr = 1.5_f64;
    let peak = wavefront_curvature(zr, zr).unwrap();
    assert!(common::close(peak, 1.0 / (2.0 * zr), 4.0));
    for z in [0.0, 0.5, zr, 2.0, 1e25] {
        let positive = wavefront_curvature(zr, z).unwrap();
        let negative = wavefront_curvature(zr, -z).unwrap();
        assert!(common::close(positive, -negative, 0.0));
        assert!(positive <= peak);
    }
}

#[test]
fn gouy_phase_at_range_and_in_far_field() {
    assert!(common::within(
        (gouy_phase(1.5_f64, 1.5).unwrap() - core::f64::consts::FRAC_PI_4).abs(),
        1e-15
    ));
    assert!(common::within(
        (gouy_phase(1.0_f64, 1e300).unwrap() - core::f64::consts::FRAC_PI_2).abs(),
        1e-15
    ));
}

#[test]
fn divergence_times_range_is_waist_radius() {
    let (w0, wavelength, index) = (0.001_f64, 1e-6, 1.5);
    let product = divergence_half_angle(w0, wavelength, index).unwrap()
        * rayleigh_range(w0, wavelength, index).unwrap();
    assert!(common::within((product - w0).abs(), 1e-15 * w0));
}

#[test]
fn recover_waist_from_propagated_beam() {
    let (w0, zr, index) = (0.001_f64, 1.5, 1.25);
    let wavelength = core::f64::consts::PI * index * w0 * w0 / zr;
    for z in [-3.0_f64, 0.0, 0.5, 2.0] {
        let w = beam_radius(w0, zr, z).unwrap();
        let curvature = wavefront_curvature(zr, z).unwrap();
        let waist = waist_from_beam(w, curvature, wavelength, index).unwrap();
        assert!(common::within((waist.radius - w0).abs(), 1e-13 * w0));
        assert!(common::within((waist.position + z).abs(), 1e-13 * z.abs()));
    }
}

#[test]
fn zero_waist_is_invalid() {
    assert!(matches!(
        rayleigh_range(0.0_f64, 1e-6, 1.0),
        Err(Error::InvalidInput {
            name: "waist_radius",
            ..
        })
    ));
}

#[test]
fn f32_agrees_with_f64() {
    let (w0, wavelength, index, zr, z) = (0.001_f64, 1e-6, 1.5, 2.0, 0.5);
    let small = |x| <f32 as Float>::from_f64(x);
    let a = waist_from_beam(small(w0), 0.25_f32, small(wavelength), small(index)).unwrap();
    let b = waist_from_beam(w0, 0.25, wavelength, index).unwrap();
    for (single, double) in [
        (
            rayleigh_range(small(w0), small(wavelength), small(index)).unwrap(),
            rayleigh_range(w0, wavelength, index).unwrap(),
        ),
        (
            beam_radius(small(w0), small(zr), small(z)).unwrap(),
            beam_radius(w0, zr, z).unwrap(),
        ),
        (
            wavefront_curvature(small(zr), small(z)).unwrap(),
            wavefront_curvature(zr, z).unwrap(),
        ),
        (
            gouy_phase(small(zr), small(z)).unwrap(),
            gouy_phase(zr, z).unwrap(),
        ),
        (
            divergence_half_angle(small(w0), small(wavelength), small(index)).unwrap(),
            divergence_half_angle(w0, wavelength, index).unwrap(),
        ),
        (a.radius, b.radius),
        (a.position, b.position),
    ] {
        assert!(common::within(
            (f64::from(single) - double).abs(),
            1e-5 * double.abs()
        ));
    }
}
