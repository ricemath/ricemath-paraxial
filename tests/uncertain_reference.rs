//! Replay of `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`
//! with mpmath at 50 digits): every `_propagate` gradient agrees at the relative tolerance 1e-9.
use ricemath_paraxial::beam::{
    mode_matching_distances_propagate, mode_overlap_propagate, transform_q_propagate,
    waist_after_system_propagate,
};
use ricemath_paraxial::cardinal::{
    cardinal_points_propagate, matrix_from_cardinal_propagate, system_image_propagate,
};
use ricemath_paraxial::cavity::{
    cavity_waist_propagate, g_parameter_propagate, gouy_phase_one_pass_propagate,
    mirror_spot_radii_propagate, round_trip_gouy_propagate, round_trip_q_propagate,
    round_trip_stability_propagate,
};
use ricemath_paraxial::gaussian::{
    beam_radius_propagate, gouy_phase_propagate, rayleigh_range_propagate,
    wavefront_curvature_propagate,
};
use ricemath_paraxial::matrix::{
    compose_propagate, determinant_propagate, matrix_power_propagate, trace_ray_propagate,
};

const TOLERANCE: f64 = 1e-9;

fn arr<const N: usize>(x: &[f64]) -> [f64; N] {
    x.try_into()
        .expect("the row has the wrong number of inputs")
}

/// The gradient of each named output at the point `x`.
fn gradients(function: &str, output: &str, x: &[f64]) -> Vec<f64> {
    match function {
        "rayleigh_range" => rayleigh_range_propagate(arr::<3>(x), [0.0; 3], None)
            .unwrap()
            .gradient
            .to_vec(),
        "beam_radius" => beam_radius_propagate(arr::<3>(x), [0.0; 3], None)
            .unwrap()
            .gradient
            .to_vec(),
        "wavefront_curvature" => wavefront_curvature_propagate(arr::<2>(x), [0.0; 2], None)
            .unwrap()
            .gradient
            .to_vec(),
        "gouy_phase" => gouy_phase_propagate(arr::<2>(x), [0.0; 2], None)
            .unwrap()
            .gradient
            .to_vec(),
        "g_parameter" => g_parameter_propagate(arr::<2>(x), [0.0; 2], None)
            .unwrap()
            .gradient
            .to_vec(),
        "gouy_phase_one_pass" => gouy_phase_one_pass_propagate(arr::<3>(x), [0.0; 3], None)
            .unwrap()
            .gradient
            .to_vec(),
        other => gradients_two(other, output, x),
    }
}

/// The functions with more than one output.
fn gradients_two(function: &str, output: &str, x: &[f64]) -> Vec<f64> {
    match function {
        "system_image" => {
            let r = system_image_propagate(arr::<5>(x), [0.0; 5], None).unwrap();
            match output {
                "distance" => r.distance,
                _ => r.magnification,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        "matrix_from_cardinal" => {
            let r = matrix_from_cardinal_propagate(arr::<5>(x), [0.0; 5], None).unwrap();
            match output {
                "a" => r.a,
                "b" => r.b,
                "c" => r.c,
                _ => r.d,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        "cardinal_points" => {
            let r = cardinal_points_propagate(arr::<6>(x), [0.0; 6], None).unwrap();
            match output {
                "power" => r.power,
                "front_focal_point" => r.front_focal_point,
                "back_focal_point" => r.back_focal_point,
                "front_principal_point" => r.front_principal_point,
                "back_principal_point" => r.back_principal_point,
                "front_nodal_point" => r.front_nodal_point,
                _ => r.back_nodal_point,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        "cavity_waist" => {
            let r = cavity_waist_propagate(arr::<4>(x), [0.0; 4], None).unwrap();
            match output {
                "radius" => r.radius,
                _ => r.position,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        "mirror_spot_radii" => {
            let r = mirror_spot_radii_propagate(arr::<4>(x), [0.0; 4], None).unwrap();
            match output {
                "spot_1" => r.spot_1,
                _ => r.spot_2,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        "waist_after_system" => {
            let r = waist_after_system_propagate(arr::<9>(x), [0.0; 9], None).unwrap();
            match output {
                "radius" => r.radius,
                _ => r.position,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        "mode_matching_distances" => {
            let r = mode_matching_distances_propagate(arr::<5>(x), [0.0; 5], None).unwrap();
            match output {
                "distance_in" => r.distance_in,
                _ => r.distance_out,
            }
            .unwrap()
            .gradient
            .to_vec()
        }
        other => gradients_grouped(other, output, x),
    }
}

/// Pick the gradient of the named output of a many-output result; the output must be available.
fn pick<const N: usize, const M: usize>(
    p: ricemath_paraxial::uncertain::PropagatedMany<f64, N, M>,
    names: [&str; M],
    output: &str,
) -> Vec<f64> {
    let k = names.iter().position(|n| *n == output).unwrap();
    assert!(p.outputs[k].is_ok());
    p.gradient[k].to_vec()
}

/// The functions with a grouped input (matrices and complex beam parameters).
fn gradients_grouped(function: &str, output: &str, x: &[f64]) -> Vec<f64> {
    let abcd = ["a", "b", "c", "d"];
    match function {
        "compose" => pick(
            compose_propagate(arr::<8>(x), [0.0; 8], None).unwrap(),
            abcd,
            output,
        ),
        "determinant" => determinant_propagate(arr::<4>(x), [0.0; 4], None)
            .unwrap()
            .gradient
            .to_vec(),
        "trace_ray" => pick(
            trace_ray_propagate(arr::<6>(x), [0.0; 6], None).unwrap(),
            ["height", "slope"],
            output,
        ),
        "matrix_power" => pick(
            matrix_power_propagate(arr::<4>(x), [0.0; 4], None, 3).unwrap(),
            abcd,
            output,
        ),
        "transform_q" => pick(
            transform_q_propagate(arr::<6>(x), [0.0; 6], None).unwrap(),
            ["re", "im"],
            output,
        ),
        "mode_overlap" => mode_overlap_propagate(arr::<4>(x), [0.0; 4], None)
            .unwrap()
            .gradient
            .to_vec(),
        "round_trip_q" => pick(
            round_trip_q_propagate(arr::<4>(x), [0.0; 4], None).unwrap(),
            ["re", "im"],
            output,
        ),
        "round_trip_gouy" => round_trip_gouy_propagate(arr::<4>(x), [0.0; 4], None)
            .unwrap()
            .gradient
            .to_vec(),
        "round_trip_stability" => round_trip_stability_propagate(arr::<4>(x), [0.0; 4], None)
            .unwrap()
            .gradient
            .to_vec(),
        other => panic!("the function {other} has no replay"),
    }
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(';').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn every_gradient_agrees_with_the_mpmath_reference() {
    let rows = include_str!("data/uncertain_reference.tsv");
    let mut count = 0;
    let mut functions = std::collections::BTreeSet::new();
    for line in rows.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 4, "{line}");
        let want = numbers(f[3]);
        let got = gradients(f[0], f[1], &numbers(f[2]));
        assert_eq!(want.len(), got.len(), "{line}");
        let scale = want.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
        for (i, (w, g)) in want.iter().zip(&got).enumerate() {
            // a partial derivative that is exactly 0 is compared on the scale of the row
            let bound = TOLERANCE * w.abs().max(if *w == 0.0 { scale } else { 0.0 });
            assert!(
                (w - g).abs() <= bound,
                "{} {} input {i}: {g} against {w}",
                f[0],
                f[1]
            );
        }
        functions.insert(f[0].to_string());
        count += 1;
    }
    assert_eq!(functions.len(), 22);
    assert!(count >= 42);
}
