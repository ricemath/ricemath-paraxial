//! System-image and inverse-cardinal replay (O/X) and optical identities (P).
#[cfg(test)]
mod common;
use ricemath_paraxial::cardinal::{cardinal_points, matrix_from_cardinal, system_image};
use ricemath_paraxial::{Error, Float, RayMatrix, determinant, thin_lens, thin_lens_image};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, input, error, oracle, scales, factors, independent] = cells.as_slice()
        else {
            panic!("invalid row: {line}");
        };
        let a = common::args::<T>(input);
        let (i, result) = match (*function, a.as_slice()) {
            ("system_image", &[a, b, c, d, s]) => (
                0,
                system_image(RayMatrix::new(a, b, c, d), s)
                    .map(|v| vec![v.distance, v.magnification]),
            ),
            ("matrix_from_cardinal", &[p, h, k, n, q]) => (
                1,
                matrix_from_cardinal(p, h, k, n, q).map(|v| vec![v.a, v.b, v.c, v.d]),
            ),
            _ => panic!("unknown row: {line}"),
        };
        counts[i] += 1;
        if *error != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error)
                    || (*error == "NoValue" && matches!(result, Err(Error::NoValue { .. }))),
                "{line}: {result:?}"
            );
            continue;
        }
        let parse = |s: &str| s.split(';').map(common::num).collect::<Vec<_>>();
        let (o, scale, k, x) = (
            parse(oracle),
            parse(scales),
            parse(factors),
            parse(independent),
        );
        let result = result.unwrap();
        assert_eq!(result.len(), o.len());
        assert_eq!(o.len(), scale.len());
        assert_eq!(o.len(), k.len());
        assert_eq!(o.len(), x.len());
        for ((((y, o), scale), k), x) in result.iter().zip(o).zip(scale).zip(k).zip(x) {
            assert!(k >= 16.0 && scale.is_finite());
            assert!(
                common::within((y.to_f64() - o).abs(), k * common::eps::<T>() * scale),
                "{line}"
            );
            assert!(
                common::within((x - o).abs(), 1e-6 * scale.max(1.0)),
                "X: {line}"
            );
        }
    }
    assert!(counts.iter().all(|&n| n >= 20));
}

fn properties<T: Float>() {
    let t = T::from_f64;
    let close = |a: T, b: T| {
        assert!(common::within(
            (a - b).abs().to_f64(),
            64.0 * common::eps::<T>() * (1.0 + a.abs().to_f64() + b.abs().to_f64())
        ))
    };
    for f in [-2.0, 0.25, 3.0] {
        for s in [-3.0, 0.0, 0.125, 0.5, 4.0] {
            let a = system_image(thin_lens(t(f)).unwrap(), t(s)).unwrap();
            let b = thin_lens_image(t(f), t(s)).unwrap();
            close(a.distance, b.distance);
            close(a.magnification, b.magnification);
        }
    }
    for p in [-3.0, 0.125, 2.0] {
        for (h, k, n, q) in [
            (0.0, 0.0, 1.0, 1.0),
            (-0.25, 0.125, 1.0, 1.5),
            (0.5, -0.25, 1.75, 1.0),
        ] {
            let m = matrix_from_cardinal(t(p), t(h), t(k), t(n), t(q)).unwrap();
            let c = cardinal_points(m, t(n), t(q)).unwrap();
            close(c.power, t(p));
            close(c.front_principal_point, t(h));
            close(c.back_principal_point, t(k));
            close(determinant(m).unwrap(), t(n / q));
        }
    }
}

#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/system_image.tsv"));
    replay::<f32>(include_str!("data/system_image_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}
