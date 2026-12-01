//! Round-trip oracle replay (O, S, X), fixed points and two-mirror consistency (P).
use ricemath_paraxial::beam::transform_q;
use ricemath_paraxial::cavity::{
    cavity_waist, gouy_phase_one_pass, round_trip_gouy, round_trip_q, round_trip_stability,
};
use ricemath_paraxial::matrix::{curved_mirror, propagation, system_matrix};
use ricemath_paraxial::{Error, Float, RayMatrix};

fn number(s: &str) -> f64 {
    s.parse().unwrap()
}

fn replay<T: Float>(data: &str) {
    let mut rows = 0;
    let mut errors = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let mut cells = line.split('\t');
        let function = cells.next().unwrap();
        let variant = cells.next().unwrap();
        let mut args = cells
            .next()
            .unwrap()
            .split(';')
            .map(|s| T::from_f64(number(s)));
        let m = RayMatrix::new(
            args.next().unwrap(),
            args.next().unwrap(),
            args.next().unwrap(),
            args.next().unwrap(),
        );
        let error = cells.next().unwrap();
        let result = match function {
            "round_trip_q" => round_trip_q(m).map(|q| {
                if variant
                    .rsplit_once('.')
                    .is_some_and(|(_, field)| field == "re")
                {
                    q.re
                } else {
                    q.im
                }
            }),
            "round_trip_gouy" => round_trip_gouy(m),
            "round_trip_stability" => round_trip_stability(m),
            _ => {
                assert_eq!(function, "round_trip_stability");
                round_trip_stability(m)
            }
        };
        rows += 1;
        if error != "-" {
            assert!(
                matches!(result, Err(Error::NoValue { .. })),
                "{line}: {result:?}"
            );
            errors += 1;
            continue;
        }
        let o = number(cells.next().unwrap());
        let _decimal = cells.next().unwrap();
        let scale = number(cells.next().unwrap());
        let k = number(cells.next().unwrap());
        let x = number(cells.next().unwrap());
        assert!(k >= 16.0 && scale.is_finite());
        let y = result.unwrap().to_f64();
        assert!(
            (y - o).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {y}"
        );
        assert!((x - o).abs() <= 1e-6 * scale.max(1.0), "route X: {line}");
        let q = round_trip_q(m).unwrap();
        let fixed = transform_q(m, q).unwrap();
        // Rounded ABCD entries perturb the unit determinant; near an edge the
        // fixed-point residual is amplified by the inverse stability root.
        let t = round_trip_stability(m).unwrap().to_f64();
        let tolerance = k * T::EPSILON.to_f64() * q.re.to_f64().hypot(q.im.to_f64())
            / ((1.0 - t) * (1.0 + t)).sqrt();
        assert!(
            (fixed.re.to_f64() - q.re.to_f64()).abs() <= tolerance,
            "fixed point: {line}, {q:?} -> {fixed:?}, tolerance {tolerance}"
        );
        assert!(
            (fixed.im.to_f64() - q.im.to_f64()).abs() <= tolerance,
            "fixed point: {line}, {q:?} -> {fixed:?}, tolerance {tolerance}"
        );
        assert!(q.im > T::ZERO);
    }
    assert_eq!(
        (rows, errors),
        if T::MANTISSA_DIGITS == 24 {
            (74, 30)
        } else {
            (78, 18)
        }
    );
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/round_trip.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/round_trip_f32.tsv"));
}

fn cavity_property<T: Float>() {
    for (length, c1, c2) in [(1.0, 0.2, 0.4), (2.0, 0.8, 0.7), (1.0, 0.0, 0.5)] {
        let (l, c1, c2) = (T::from_f64(length), T::from_f64(c1), T::from_f64(c2));
        let m = system_matrix(&[
            propagation(l).unwrap(),
            curved_mirror(c2).unwrap(),
            propagation(l).unwrap(),
            curved_mirror(c1).unwrap(),
        ])
        .unwrap();
        let q = round_trip_q(m).unwrap();
        let w = cavity_waist(l, c1, c2, T::ONE).unwrap();
        let tol = 64.0 * T::EPSILON.to_f64();
        assert!((q.re + w.position).abs().to_f64() <= tol * length);
        assert!((q.im - T::PI * w.radius * w.radius).abs().to_f64() <= tol * length);
        let phase = round_trip_gouy(m).unwrap();
        let expected = T::TWO * gouy_phase_one_pass(l, c1, c2).unwrap();
        assert!((phase - expected).abs().to_f64() <= tol);
    }
}
#[test]
fn two_mirror_consistency() {
    cavity_property::<f64>();
    cavity_property::<f32>();
}

#[test]
fn invalid_elements_are_rejected_first() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for m in [
            RayMatrix::new(v, 1.0, -1.0, 0.0),
            RayMatrix::new(0.0, v, -1.0, 0.0),
            RayMatrix::new(0.0, 1.0, v, 0.0),
            RayMatrix::new(0.0, 1.0, -1.0, v),
        ] {
            assert!(matches!(
                round_trip_q(m),
                Err(Error::InvalidInput { name: "m", .. })
            ));
            assert!(matches!(
                round_trip_gouy(m),
                Err(Error::InvalidInput { name: "m", .. })
            ));
            assert!(matches!(
                round_trip_stability(m),
                Err(Error::InvalidInput { name: "m", .. })
            ));
        }
    }
}
