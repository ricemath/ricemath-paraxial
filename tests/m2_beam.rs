//! M2 and mode Gouy oracle replay (O, X), reductions and mode equivalence (P).
use ricemath_paraxial::gaussian::{
    divergence_half_angle, divergence_half_angle_m2, gouy_phase, gouy_phase_hermite_gauss,
    gouy_phase_laguerre_gauss, rayleigh_range, rayleigh_range_m2,
};
use ricemath_paraxial::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    let mut errors = [0; 4];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, _variant, input, error, o, _decimal, scale, k, x] = cells.as_slice() else {
            panic!("invalid row: {line}");
        };
        let args: Vec<_> = input.split(';').collect();
        let [a, b, c, d] = args.as_slice() else {
            panic!("invalid args: {line}")
        };
        let parse = |s: &str| T::from_f64(s.parse().unwrap());
        let (i, result) = match *function {
            "rayleigh_range_m2" => (0, rayleigh_range_m2(parse(a), parse(b), parse(c), parse(d))),
            "divergence_half_angle_m2" => (
                1,
                divergence_half_angle_m2(parse(a), parse(b), parse(c), parse(d)),
            ),
            "gouy_phase_hermite_gauss" => (
                2,
                gouy_phase_hermite_gauss(
                    parse(a),
                    parse(b),
                    c.parse().unwrap(),
                    d.parse().unwrap(),
                ),
            ),
            "gouy_phase_laguerre_gauss" => (
                3,
                gouy_phase_laguerre_gauss(
                    parse(a),
                    parse(b),
                    c.parse().unwrap(),
                    d.parse().unwrap(),
                ),
            ),
            _ => panic!("unknown function: {function}"),
        };
        counts[i] += 1;
        if *error != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error),
                "{line}"
            );
            errors[i] += 1;
            continue;
        }
        let [o, scale, k, x] = [o, scale, k, x].map(|s| s.parse::<f64>().unwrap());
        let y = result.unwrap().to_f64();
        assert!(
            (y - o).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {y}"
        );
        assert!((x - o).abs() <= 1e-6 * scale.max(1.0), "route X: {line}");
        assert!(k >= 16.0 && scale.is_finite());
    }
    assert_eq!(counts, [45, 45, 175, 177]);
    assert_eq!(errors, [21, 21, 8, 8]);
}

#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/m2_beam.tsv"));
    replay::<f32>(include_str!("data/m2_beam_f32.tsv"));
}

fn properties<T: Float>() {
    let same = |a: T, b: T| assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    for (w, lam, n) in [(1e-3, 1e-6, 1.0), (1e-20, 1e-20, 1.5), (1e10, 1e-10, 2.0)] {
        let (w, lam, n) = (T::from_f64(w), T::from_f64(lam), T::from_f64(n));
        same(
            rayleigh_range_m2(w, lam, n, T::ONE).unwrap(),
            rayleigh_range(w, lam, n).unwrap(),
        );
        same(
            divergence_half_angle_m2(w, lam, n, T::ONE).unwrap(),
            divergence_half_angle(w, lam, n).unwrap(),
        );
    }
    for z in [-1e25, -1.0, -0.0, 0.0, 1e-25, 1.0, 1e20] {
        let z = T::from_f64(z);
        same(
            gouy_phase_hermite_gauss(T::ONE, z, 0, 0).unwrap(),
            gouy_phase(T::ONE, z).unwrap(),
        );
        same(
            gouy_phase_laguerre_gauss(T::ONE, z, 0, 0).unwrap(),
            gouy_phase(T::ONE, z).unwrap(),
        );
        for p in 0..=20 {
            for l in -20_i32..=20 {
                same(
                    gouy_phase_hermite_gauss(T::ONE, z, 2 * p, l.unsigned_abs()).unwrap(),
                    gouy_phase_laguerre_gauss(T::ONE, z, p, l).unwrap(),
                );
            }
        }
    }
    let extreme = gouy_phase_hermite_gauss(T::ONE, T::ONE, u32::MAX, u32::MAX).unwrap();
    same(extreme, T::from_f64(8_589_934_591.0) * T::ONE.atan2(T::ONE));
    let extreme = gouy_phase_laguerre_gauss(T::ONE, T::ONE, u32::MAX, i32::MIN).unwrap();
    same(
        extreme,
        T::from_f64(10_737_418_239.0) * T::ONE.atan2(T::ONE),
    );
    assert!(matches!(
        rayleigh_range_m2(T::ZERO, T::NAN, T::ZERO, T::ZERO),
        Err(Error::InvalidInput {
            name: "waist_radius",
            ..
        })
    ));
    assert!(matches!(
        rayleigh_range_m2(T::MAX, T::ONE, T::ONE, T::ONE),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        divergence_half_angle_m2(T::ONE, T::MAX, T::ONE, T::TWO),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn reductions_and_mode_equivalence() {
    properties::<f64>();
    properties::<f32>();
}
