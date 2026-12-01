//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num};
use ricemath_paraxial::Float;

const PLAN: [&str; 25] = [
    "beam_radius",
    "cardinal_points",
    "cavity_waist",
    "compose",
    "curved_interface",
    "curved_mirror",
    "determinant",
    "divergence_half_angle",
    "g_parameter",
    "gouy_phase",
    "gouy_phase_one_pass",
    "mirror_spot_radii",
    "propagation",
    "rayleigh_range",
    "surface_seidel",
    "system_matrix",
    "thick_lens_focal_length",
    "thick_lens_matrix",
    "thin_lens",
    "thin_lens_image",
    "trace_ray",
    "transform_q",
    "waist_after_system",
    "waist_from_beam",
    "wavefront_curvature",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o) = (t.col("error"), t.col("o"));
        let (s, k) = (t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row whose arguments equal `want` within a relative 1e-6
/// (the f32 file holds the rounded arguments).
fn has_value(t: &Table, function: &str, want: &[f64]) -> bool {
    let (f, a, o) = (t.col("function"), t.col("args"), t.col("o"));
    t.rows.iter().any(|r| {
        let got = common::args::<f64>(&r[a]);
        r[f] == function
            && r[o] != "-"
            && got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| (g - w).abs() <= 1e-6 * w.abs())
    })
}

/// The hard cases of `PLAN.md` have value rows in both files: a beam far from a short waist
/// (`(z / zR)^2` overflows f32), a far plane and a tiny beam for the wavefront curvature, a q
/// of `1e20 + 1e20 i`, nearly flat cavity mirrors, a distant object of a thin lens, a strongly
/// curved beam at a plane, and a Seidel row with the marginal ray through the centre of
/// curvature.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        assert!(has_value(&t, "beam_radius", &[1e-3, 1e-17, 1e3]), "{n}");
        assert!(has_value(&t, "wavefront_curvature", &[1.0, 1e25]), "{n}");
        assert!(has_value(&t, "wavefront_curvature", &[1e-25, 1e-25]), "{n}");
        let lens_q = [1.0, 0.0, -10.0, 1.0, 1e20, 1e20];
        assert!(has_value(&t, "transform_q", &lens_q), "{n}");
        let flat = [1.0, 1e-9, 1e-9, 1.064e-6];
        assert!(has_value(&t, "cavity_waist", &flat), "{n}");
        assert!(has_value(&t, "gouy_phase_one_pass", &flat[0..3]), "{n}");
        assert!(has_value(&t, "thin_lens_image", &[1e10, 1e30]), "{n}");
        let curved = [1e-20, 1e33, 1e-6, 1.0];
        assert!(has_value(&t, "waist_from_beam", &curved), "{n}");
        let centre = [0.02, 1.0, 1.5, 1.0, -0.02, 0.4, -0.1];
        assert!(has_value(&t, "surface_seidel", &centre), "{n}");
    }
}
