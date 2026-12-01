//! Cardinal-point fixture replays (routes O and X) and optical properties (route P).

#[cfg(test)]
mod common;

use ricemath_paraxial::cardinal::cardinal_points;
use ricemath_paraxial::matrix::{compose, curved_interface, propagation, thin_lens, trace_ray};
use ricemath_paraxial::{CardinalPoints, Error, Float, Ray, RayMatrix};

fn values<T: Float>(c: CardinalPoints<T>) -> [T; 7] {
    [
        c.power,
        c.front_focal_point,
        c.back_focal_point,
        c.front_principal_point,
        c.back_principal_point,
        c.front_nodal_point,
        c.back_nodal_point,
    ]
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("cardinal_points", |v, a| {
        cardinal_points(common::matrix(&a[0..4]), a[4], a[5]).map(|c| {
            common::field(
                v,
                &[
                    ("power", c.power),
                    ("front_focal_point", c.front_focal_point),
                    ("back_focal_point", c.back_focal_point),
                    ("front_principal_point", c.front_principal_point),
                    ("back_principal_point", c.back_principal_point),
                    ("front_nodal_point", c.front_nodal_point),
                    ("back_nodal_point", c.back_nodal_point),
                ],
            )
        })
    });
    assert_eq!((r.rows, r.error_rows), (79, 9));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn thin_lens_cardinal_points() {
    for f in [0.125_f64, 0.3, 2.0, -0.5] {
        let c = cardinal_points(thin_lens(f).unwrap(), 1.0, 1.0).unwrap();
        for (actual, expected) in values(c)
            .into_iter()
            .zip([1.0 / f, -f, f, 0.0, 0.0, 0.0, 0.0])
        {
            assert!(common::close(actual, expected, 4.0));
        }
    }
}

#[test]
fn front_focus_emits_parallel_ray_and_nodal_equals_principal() {
    let m = compose(
        propagation(0.07_f64).unwrap(),
        compose(thin_lens(0.3).unwrap(), propagation(0.02).unwrap()).unwrap(),
    )
    .unwrap();
    let c = cardinal_points(m, 1.0, 1.0).unwrap();
    let from_focus = compose(m, propagation(-c.front_focal_point).unwrap()).unwrap();
    let ray = trace_ray(from_focus, Ray::new(0.0, 1.0)).unwrap();
    assert!(ray.slope.abs() <= 1e-14);
    assert!(common::close(
        c.front_nodal_point,
        c.front_principal_point,
        0.0
    ));
    assert!(common::close(
        c.back_nodal_point,
        c.back_principal_point,
        0.0
    ));
}

#[test]
fn input_propagation_shifts_only_front_points() {
    let m = compose(
        propagation(0.2_f64).unwrap(),
        curved_interface(0.02, 1.0, 1.5).unwrap(),
    )
    .unwrap();
    let c = cardinal_points(m, 1.0, 1.5).unwrap();
    for d in [-0.25, 0.125] {
        // Moving the input plane forward by d removes d of input propagation.
        let shifted =
            cardinal_points(compose(m, propagation(-d).unwrap()).unwrap(), 1.0, 1.5).unwrap();
        let expected = [
            c.power,
            c.front_focal_point - d,
            c.back_focal_point,
            c.front_principal_point - d,
            c.back_principal_point,
            c.front_nodal_point - d,
            c.back_nodal_point,
        ];
        for (actual, expected) in values(shifted).into_iter().zip(expected) {
            // Subtracting D - r amplifies rounding by 1 / |C| for front points.
            let bound = 16.0 * f64::EPSILON * (expected.abs() + 1.0 / m.c.abs());
            assert!(common::within((actual - expected).abs(), bound));
        }
    }
}

#[test]
fn focal_lengths_in_different_media() {
    let c = cardinal_points(curved_interface(0.02_f64, 1.0, 1.5).unwrap(), 1.0, 1.5).unwrap();
    assert!(common::close(
        c.back_focal_point - c.back_principal_point,
        1.5 / c.power,
        4.0
    ));
    assert!(common::close(
        c.front_principal_point - c.front_focal_point,
        1.0 / c.power,
        4.0
    ));
}

#[test]
fn f32_agrees_with_f64() {
    let m64 = RayMatrix::new(0.75_f64, 0.125, -2.0, 0.5);
    let m32 = RayMatrix::new(0.75_f32, 0.125, -2.0, 0.5);
    let c64 = cardinal_points(m64, 1.0, 1.5).unwrap();
    let c32 = cardinal_points(m32, 1.0, 1.5).unwrap();
    for (x, y) in values(c32).into_iter().zip(values(c64)) {
        assert!((f64::from(x) - y).abs() <= 1e-5 * y.abs());
    }
}

#[test]
fn afocal_and_nonfinite_results_have_no_value() {
    for c in [0.0_f64, -0.0, f64::MIN_POSITIVE] {
        let m = RayMatrix::new(4.0, 0.0, c, 1.0);
        assert!(matches!(
            cardinal_points(m, 1.0, 1.0),
            Err(Error::NoValue { .. })
        ));
    }
    let m = RayMatrix::new(1.0_f64, 0.0, -2.0, 1.0);
    assert!(matches!(
        cardinal_points(m, 1.0, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn invalid_inputs_are_checked_in_argument_order() {
    let bad = RayMatrix::new(1.0_f64, f64::NAN, 0.0, 1.0);
    assert!(matches!(
        cardinal_points(bad, 0.0, 0.0),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    let afocal = RayMatrix::<f64>::identity();
    assert!(matches!(
        cardinal_points(afocal, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "index_in",
            ..
        })
    ));
    assert!(matches!(
        cardinal_points(afocal, 1.0, f64::INFINITY),
        Err(Error::InvalidInput {
            name: "index_out",
            ..
        })
    ));
}
