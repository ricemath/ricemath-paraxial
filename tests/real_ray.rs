//! Real (exact) meridional ray trace: oracle replay (O, X) and properties (P).
use ricemath_paraxial::matrix::{curved_interface, real_refract, real_transfer, trace_ray};
use ricemath_paraxial::{Error, Float, Ray};

fn replay<T: Float>(data: &str, expected: (usize, usize)) {
    let (mut rows, mut errors) = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, variant, input, error, o, _decimal, scale, k, x] = cells.as_slice() else {
            panic!("invalid fixture row: {line}");
        };
        if *function == "real_transfer" {
            let [d, y, t]: [T; 3] = input
                .split(';')
                .map(|s| T::from_f64(s.parse().unwrap()))
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let [o, scale, k] = [o, scale, k].map(|s| s.parse::<f64>().unwrap());
            let r = real_transfer(d, Ray::new(y, t)).unwrap();
            assert!(
                (r.height.to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
                "{line}"
            );
            assert_eq!(r.slope.to_f64().to_bits(), t.to_f64().to_bits());
            assert!(
                (x.parse::<f64>().unwrap() - o).abs() <= 1e-6 * scale.max(1.0),
                "{line}"
            );
            rows += 1;
            continue;
        }
        assert_eq!(*function, "real_refract");
        let [c, n1, n2, y, t]: [T; 5] = input
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let result = real_refract(c, n1, n2, Ray::new(y, t));
        rows += 1;
        if *error != "-" {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{line}");
            errors += 1;
            continue;
        }
        let [o, scale, k, x] = [o, scale, k, x].map(|s| s.parse::<f64>().unwrap());
        let r = result.unwrap();
        let got = if variant.ends_with(".height") {
            r.height
        } else {
            r.slope
        }
        .to_f64();
        assert!((got - o).abs() <= k * T::EPSILON.to_f64() * scale, "{line}");
        assert!((x - o).abs() <= 1e-6 * scale.max(1.0), "route X: {line}");
        assert!(k >= 16.0);
    }
    assert_eq!((rows, errors), expected);
}

#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/real_ray.tsv"), (272, 62));
    replay::<f32>(include_str!("data/real_ray_f32.tsv"), (272, 62));
}

#[test]
fn paraxial_limit() {
    for (c, n1, n2) in [(0.5_f64, 1.0, 1.5), (-0.3, 1.5, 1.0), (1.0, 1.0, 2.0)] {
        let m = curved_interface(c, n1, n2).unwrap();
        for (y, t) in [(1e-6, 2e-6), (-3e-6, 1e-6), (2e-6, -4e-6)] {
            let p = trace_ray(m, Ray::new(y, t)).unwrap();
            let r = real_refract(c, n1, n2, Ray::new(y, t)).unwrap();
            assert!((r.height - p.height).abs() <= 1e-16, "{c} {y}");
            assert!((r.slope - p.slope).abs() <= 1e-16, "{c} {y}");
        }
    }
}

#[test]
fn reversed_ray_traces_back() {
    for (c, n1, n2, y, t) in [(0.5_f64, 1.0, 1.5, 0.8, 0.3), (-1.0, 1.0, 1.7, 0.4, -0.2)] {
        let r = real_refract(c, n1, n2, Ray::new(y, t)).unwrap();
        // The mirror image z -> -z: curvature -c, the indices swapped, slope -t'.
        let b = real_refract(-c, n2, n1, Ray::new(r.height, -r.slope)).unwrap();
        assert!((b.height - y).abs() <= 1e-13, "{c}");
        assert!((b.slope + t).abs() <= 1e-13, "{c}");
    }
}

#[test]
fn plane_obeys_snell() {
    for (n1, n2, t) in [(1.0_f64, 1.5, 0.7), (1.5, 1.0, 0.3), (1.0, 2.0, -1.5)] {
        let r = real_refract(0.0, n1, n2, Ray::new(0.25, t)).unwrap();
        let sin = |s: f64| s / (1.0 + s * s).sqrt();
        assert!((n2 * sin(r.slope) - n1 * sin(t)).abs() <= 1e-15);
        assert!((r.height - 0.25).abs() <= 1e-15);
    }
}

#[test]
fn transfer_returns() {
    let ray = Ray::new(0.3_f64, 0.4);
    let there = real_transfer(2.5, ray).unwrap();
    assert!((there.height - 1.3).abs() <= 1e-15);
    let back = real_transfer(-2.5, there).unwrap();
    assert!(
        (back.height - ray.height).abs() <= 1e-15 && back.slope.to_bits() == ray.slope.to_bits()
    );
    assert!(matches!(
        real_transfer(f64::NAN, ray),
        Err(Error::InvalidInput {
            name: "distance",
            ..
        })
    ));
}
