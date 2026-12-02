//! GRIN and matrix-power oracle replay and identities in both precisions.
#[cfg(test)]
mod common;
use ricemath_paraxial::matrix::{compose, determinant, grin_medium, matrix_power, propagation};
use ricemath_paraxial::{Error, Float, RayMatrix};

fn entries<T: Float>(m: RayMatrix<T>) -> [T; 4] {
    [m.a, m.b, m.c, m.d]
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, input, exponent, error, oracle, scale, k, cross] = cells.as_slice() else {
            panic!("invalid row: {line}");
        };
        let a = common::args::<T>(input);
        let (i, result) = match (*function, a.as_slice()) {
            ("grin_medium", &[l, g]) => (0, grin_medium(l, g)),
            ("matrix_power", &[a, b, c, d]) => (
                1,
                matrix_power(RayMatrix::new(a, b, c, d), exponent.parse().unwrap()),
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
        let bound = common::num(k) * common::eps::<T>() * common::num(scale);
        for ((y, o), x) in entries(result.unwrap())
            .into_iter()
            .zip(common::args::<f64>(oracle))
            .zip(common::args::<f64>(cross))
        {
            assert!(
                common::within((y.to_f64() - o).abs(), bound),
                "O: {line}: {y}"
            );
            assert!(
                common::within((x - o).abs(), 1e-6 * common::num(scale).max(1.0)),
                "X: {line}"
            );
            assert!(common::within(
                (y.to_f64() - x).abs(),
                bound + (x - o).abs()
            ));
        }
        assert!(common::num(k) >= 16.0 && bound.is_finite());
    }
    assert!(counts.iter().all(|&n| n >= 20));
}
fn properties<T: Float>() {
    let near = |a: T, b: T| {
        assert!(common::within(
            (a - b).abs().to_f64(),
            4096.0 * common::eps::<T>() * (1.0 + a.abs().to_f64() + b.abs().to_f64())
        ))
    };
    for l in [-2.0, 0.0, 1e-9, 0.25, 3.0] {
        for g in [0.0, 1e-9, 0.5, 2.0] {
            let (l, g) = (T::from_f64(l), T::from_f64(g));
            let m = grin_medium(l, g).unwrap();
            near(determinant(m).unwrap(), T::ONE);
            for n in [0, 1, 2, 7, 1000] {
                let p = matrix_power(m, n).unwrap();
                let q = grin_medium(l * T::from_f64(f64::from(n)), g).unwrap();
                for (a, b) in entries(p).into_iter().zip(entries(q)) {
                    near(a, b);
                }
            }
        }
    }
    for m in [
        propagation(T::MAX).unwrap(),
        RayMatrix::new(T::ONE, T::TWO, T::ZERO, T::HALF),
    ] {
        for (a, b) in entries(matrix_power(m, 1).unwrap())
            .into_iter()
            .zip(entries(m))
        {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
    }
    for m in [
        RayMatrix::new(T::ONE, T::HALF, -T::HALF, T::ONE),
        propagation(T::HALF).unwrap(),
    ] {
        for (a, b) in [(0, 3), (1, 2), (7, 11)] {
            let p = matrix_power(m, a + b).unwrap();
            let q = compose(matrix_power(m, a).unwrap(), matrix_power(m, b).unwrap()).unwrap();
            for (a, b) in entries(p).into_iter().zip(entries(q)) {
                near(a, b);
            }
        }
    }
    for (a, b) in entries(grin_medium(T::MAX, T::ZERO).unwrap())
        .into_iter()
        .zip(entries(propagation(T::MAX).unwrap()))
    {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
}
#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/grin_power.tsv"));
    replay::<f32>(include_str!("data/grin_power_f32.tsv"));
}
#[test]
fn identities_both_precisions() {
    properties::<f64>();
    properties::<f32>();
}
