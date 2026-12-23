//! Tests of the `_u` and `_propagate` forms of the cavity functions.
use ricemath_paraxial::cavity::*;
use ricemath_paraxial::uncertain::Measured;
use ricemath_paraxial::{cavity_waist, gouy_phase_one_pass, mirror_spot_radii};

const X: [f64; 4] = [1.0, 0.3, 0.6, 1e-6];

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn values_equal_plain_bits_and_exact_has_zero_std_dev() {
    let e = Measured::exact;
    let w = cavity_waist_u(e(X[0]), e(X[1]), e(X[2]), e(X[3])).unwrap();
    let p = cavity_waist(X[0], X[1], X[2], X[3]).unwrap();
    let r = w.radius.unwrap();
    assert_eq!(r.value.to_bits(), p.radius.to_bits());
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(w.position.unwrap().value.to_bits(), p.position.to_bits());
    let s = mirror_spot_radii_u(e(X[0]), e(X[1]), e(X[2]), e(X[3])).unwrap();
    let (a, b) = mirror_spot_radii(X[0], X[1], X[2], X[3]).unwrap();
    assert_eq!(s.spot_1.unwrap().value.to_bits(), a.to_bits());
    assert_eq!(s.spot_2.unwrap().value.to_bits(), b.to_bits());
    let g = gouy_phase_one_pass_u(e(X[0]), e(X[1]), e(X[2])).unwrap();
    assert_eq!(
        g.value.to_bits(),
        gouy_phase_one_pass(X[0], X[1], X[2]).unwrap().to_bits()
    );
    assert_eq!(g.std_dev, 0.0);
}

#[test]
fn gradient_matches_central_difference() {
    let h = 1e-6;
    let p = cavity_waist_propagate(X, [0.0; 4], None).unwrap();
    let r = p.radius.unwrap();
    let q = mirror_spot_radii_propagate(X, [0.0; 4], None).unwrap();
    let s2 = q.spot_2.unwrap();
    let go = gouy_phase_one_pass_propagate([X[0], X[1], X[2]], [0.0; 3], None).unwrap();
    for i in 0..4 {
        let (mut a, mut b) = (X, X);
        let d = h * X[i].abs();
        a[i] += d;
        b[i] -= d;
        let f = |x: [f64; 4]| cavity_waist(x[0], x[1], x[2], x[3]).unwrap();
        let fd = (f(a).radius - f(b).radius) / (2.0 * d);
        assert!(
            (fd - r.gradient[i]).abs() <= 1e-6 * fd.abs().max(1e-12),
            "radius {i}"
        );
        let fp = (f(a).position - f(b).position) / (2.0 * d);
        let pg = p.position.unwrap().gradient[i];
        assert!((fp - pg).abs() <= 1e-6 * fp.abs().max(1e-9), "position {i}");
        let g = |x: [f64; 4]| mirror_spot_radii(x[0], x[1], x[2], x[3]).unwrap().1;
        let fs = (g(a) - g(b)) / (2.0 * d);
        assert!(
            (fs - s2.gradient[i]).abs() <= 1e-6 * fs.abs().max(1e-12),
            "spot {i}"
        );
        if i < 3 {
            let k = |x: [f64; 4]| gouy_phase_one_pass(x[0], x[1], x[2]).unwrap();
            let fg = (k(a) - k(b)) / (2.0 * d);
            assert!(
                (fg - go.gradient[i]).abs() <= 1e-6 * fg.abs().max(1e-9),
                "gouy {i}"
            );
        }
    }
}

#[test]
fn confocal_is_unavailable_when_geometry_is_uncertain() {
    let e = Measured::exact;
    let w = cavity_waist_u(m(1.0, 1e-3), e(1.0), e(1.0), e(1e-6)).unwrap();
    assert!(w.radius.is_err() && w.position.is_err());
    assert!(gouy_phase_one_pass_u(m(1.0, 1e-3), e(1.0), e(1.0)).is_err());
    // exact geometry, uncertain wavelength: the slope is single
    let w = cavity_waist_u(e(1.0), e(1.0), e(1.0), m(1e-6, 1e-8)).unwrap();
    let r = w.radius.unwrap();
    assert!((r.std_dev / r.value - 0.005).abs() < 1e-12);
    // propagate promises the full gradient: unavailable at the confocal point
    let p = cavity_waist_propagate([1.0, 1.0, 1.0, 1e-6], [0.0; 4], None).unwrap();
    assert!(p.radius.is_err());
    // near the confocal point (within 2 std_dev of both g)
    let w = mirror_spot_radii_u(m(1.0, 0.01), e(0.995), e(0.995), e(1e-6)).unwrap();
    assert!(w.spot_1.is_err() && w.spot_2.is_err());
}

#[test]
fn near_the_edge_of_stability_warns() {
    let e = Measured::exact;
    let w = cavity_waist_u(m(1.0, 1e-3), e(0.3), e(0.6), e(1e-6)).unwrap();
    assert!(w.radius.unwrap().warning.is_none());
    // g1 g2 close to 1 (q close to 0)
    let w = cavity_waist_u(e(1.0), m(0.002, 0.003), e(0.002), e(1e-6)).unwrap();
    assert!(w.radius.unwrap().warning.is_some());
    // wavelength near 0
    let w = cavity_waist_u(e(1.0), e(0.3), e(0.6), m(1e-6, 6e-7)).unwrap();
    assert!(w.radius.unwrap().warning.is_some());
}

#[test]
fn monte_carlo_agrees_with_linear_propagation() {
    // fixed-seed linear congruential generator; Box-Muller normal draws
    let mut s: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(s >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let sd = [1e-4, 1e-3, 1e-3, 1e-9];
    let r = mirror_spot_radii_u(
        m(X[0], sd[0]),
        m(X[1], sd[1]),
        m(X[2], sd[2]),
        m(X[3], sd[3]),
    )
    .unwrap()
    .spot_1
    .unwrap();
    let n = 20_000_u32;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let mut x = X;
        for i in 0..4 {
            let z = (-2.0 * next().ln()).sqrt() * (core::f64::consts::TAU * next()).cos();
            x[i] += sd[i] * z;
        }
        let v = mirror_spot_radii(x[0], x[1], x[2], x[3]).unwrap().0;
        sum += v;
        sq += v * v;
    }
    let mean = sum / f64::from(n);
    let sdv = (sq / f64::from(n) - mean * mean).sqrt();
    assert!(
        (sdv / r.std_dev - 1.0).abs() < 0.05,
        "{} {}",
        sdv,
        r.std_dev
    );
}
