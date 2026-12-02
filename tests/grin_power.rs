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
fn compare<T: Float>(p: RayMatrix<T>, q: RayMatrix<T>, k: f64) {
    for (a, b) in entries(p).into_iter().zip(entries(q)) {
        let scale = 1.0 + a.abs().to_f64().max(b.abs().to_f64());
        assert!(common::within(
            (a - b).abs().to_f64(),
            k * common::eps::<T>() * scale
        ));
    }
}
fn properties<T: Float>() {
    for l in [-2.0, 0.0, 1e-9, 0.25, 3.0] {
        for g in [0.0, 1e-9, 0.5, 2.0] {
            let (l, g) = (T::from_f64(l), T::from_f64(g));
            let m = grin_medium(l, g).unwrap();
            assert!(common::close(determinant(m).unwrap(), T::ONE, 16.0));
            for n in [0, 1, 2, 7, 1000] {
                let q = grin_medium(l * T::from_f64(f64::from(n)), g).unwrap();
                compare(matrix_power(m, n).unwrap(), q, 4096.0);
            }
            compare(matrix_power(m, 1).unwrap(), m, 0.0);
            let q = compose(matrix_power(m, 7).unwrap(), matrix_power(m, 11).unwrap()).unwrap();
            compare(matrix_power(m, 18).unwrap(), q, 128.0);
        }
    }
    let m = propagation(T::MAX).unwrap();
    compare(matrix_power(m, 1).unwrap(), m, 0.0);
    compare(grin_medium(T::MAX, T::ZERO).unwrap(), m, 0.0);
    let m = RayMatrix::new(T::ONE, T::HALF, T::ZERO, T::HALF);
    let q = compose(matrix_power(m, 7).unwrap(), matrix_power(m, 11).unwrap()).unwrap();
    compare(matrix_power(m, 18).unwrap(), q, 128.0);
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
