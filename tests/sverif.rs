//! SVERIF checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, none of them in
//! `tests/fixtures/`) replayed with the route tolerances of `tests/common/mod.rs`, and the
//! tests of statements of `docs/sverif/dod.md` that had no test. Ignored tests name a finding
//! of `docs/sverif/report.md`.

//!
//! Binding replay audit (D5, current declarations; names below omit precision suffixes):
//! - C (`capi/tests/replay.rs`): no missing numerical function; all 49 replay in both
//!   precisions. InvalidInput and NoValue fixture rows check field, reason, argument
//!   position, preserved outputs and optional detail. Base-field probes additionally
//!   cover NaN and both infinities; null probes cover all base pointer positions.
//!   Success now also replays without detail. PANIC and UNKNOWN_ERROR have no generated
//!   replay rows; `capi/tests/smoke.c` checks their decoding, not panic execution.
//! - wasm (`wasm/tests/replay.mjs`): no missing numerical function in generic `call`;
//!   all 49 in both precisions check native bits, InvalidInput and NoValue status/field.
//!   Named members are sampled only for thinLens, beamRadius and realTransfer; the
//!   type checker checks the remaining signatures, not numerical named-member parity.
//!   NULL_POINTER, PANIC and BAD_CALL are absent from the fixture replay stream.
//! - Pure Go (`go/replay_test.go` and module tests): no missing numerical function;
//!   both precisions check O/X, InvalidInput names and NoValue. Reason and validation
//!   order have separate property tests, not assertions on every fixture row.
//! - Go cgo (`go/cgo/paraxialcgo_test.go`): no missing currently exposed numerical
//!   function; all 25 replay at both precisions with O bounds and pure-Go agreement.
//!   Unavailable extensions: mode_overlap, mode_matching_distances, system_image,
//!   matrix_from_cardinal, round_trip_stability, round_trip_q, round_trip_gouy,
//!   rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss,
//!   gouy_phase_laguerre_gauss, abbe_number, partial_dispersion, axial_colour,
//!   achromat_powers, secondary_spectrum, grin_medium, matrix_power, real_refract,
//!   real_transfer, system_seidel, stop_shift_seidel, thin_lens_seidel, best_form_shape.
//!   InvalidInput and NoValue replay; null, panic and unknown statuses
//!   have metadata checks only, not generated failure replay.
//! - Python (`python/tests/test_replay.py`) and Perl (`perl/t/10-replay.t` with
//!   `perl/t/lib/Replay.pm`): no missing available numerical function. Unavailable:
//!   rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss,
//!   gouy_phase_laguerre_gauss, achromat_powers, matrix_power, system_seidel.
//!   Both precisions replay InvalidInput/NoValue status and field plus success bits;
//!   null-pointer, panic and unknown-error variants have no generated replay rows.
//! - MATLAB (`matlab/tests/test_replay.m`): no missing available numerical function.
//!   Unavailable: the same seven plus mode_overlap, mode_matching_distances,
//!   system_image, matrix_from_cardinal, round_trip_stability, round_trip_q,
//!   round_trip_gouy. Both precisions check success bits and InvalidInput/NoValue
//!   fields, code, reason presence and unset numeric details. Null-pointer, panic,
//!   unknown-error variants have no generated replay rows.
//! - XLL (`excel-xll/tests/replay.c`, included by the harness): no missing registered
//!   numerical function; its 35 f64 calls replay C parity. The 14 functions absent
//!   from MATLAB are also unregistered here; f32 is unavailable. Core errors map to
//!   Excel errors, so InvalidInput and NoValue detail distinctions are not preserved.
//!   NULL_POINTER, PANIC and UNKNOWN_ERROR have no generated replay rows.
//! - pyo3: unavailable on this checkout; do not grade an absent surface as a defect.
//!
//! D6 documentation audit (a section-heading pass is not a semantic documentation pass):
//! - D6.1: no. All numerical item docs were read in src/{matrix,gaussian,beam,cavity,
//!   lens,cardinal,seidel}.rs. Core units/ranges/signs are detailed, but e.g.
//!   matrix_power does not state its matrix element units; abbe_number does not
//!   explicitly say dimensionless. Citations live in spec/*.yaml, not every item.
//! - D6.2: no. `check_fn_docs.py` passes and cargo doctests compile fenced examples,
//!   but grin_medium and matrix_power have prose-only examples, which
//!   rustdoc does not compile. Most examples use f64; no claim of full f32 examples.
//! - D6.3: no. Float documents sealed f32/f64 support and docs/wasm.md explains
//!   input rounding, but every item does not state caller-type versus f64 evaluation;
//!   grin_medium's f64 libm sin/cos followed by conversion is not described there.
//! - D6.4: yes. src/lib.rs conventions, src/types.rs and README units state common
//!   lengths, vacuum wavelength, inverse curvature, non-reduced slope and radians;
//!   gaussian item docs specify 1/e^2 intensity radii. Cavity docs explicitly require
//!   vacuum wavelength / index outside index one, rather than silently changing units.
//! - D6.5: yes. Waist docs and waist_from_beam/waist_after_system define negative
//!   upstream positions; cardinal_points identifies input/output reference planes;
//!   thin_lens_image/system_image give signed object/image conventions; cavity_waist
//!   specifies mirror 1 as its reference.
//! - D6.6: yes. PROVENANCE.md and spec citations disclose unread sources without
//!   claiming a read locator; README states small-angle limits, seidel module docs
//!   identify third order, and real_refract/real_transfer explicitly identify exact rays.
//! - D6.7: no. PLAN.md and src/lib.rs retain the original 25-function wording while
//!   check_specs.py and the C/wasm declarations have 49. Binding gaps listed above
//!   are unavailable surface extensions, not evidence that all binding work is done.
//! These documentation findings are recorded here because product docs are outside
//! this row's allowed paths. No documentation defect is silently marked as passed.
//!
//! D7 evidence and limits: PROVENANCE.md was reread; tools/check_fixtures.py passes
//! for all five manifest entries (D7.1). tools/oracle/{formulas,mirror,gen_fixtures}.py
//! use mpmath/numpy without the crate; only O/S generate reference values and the
//! mirror sets bounds. Their headers record versions and 60-digit O/S precision
//! (150 digits for the cavity route), not independent upstream-package validation
//! (D7.2). tests/common/mod.rs implements the header's O/X bounds, and C replay checks
//! exact core bits, not an independent oracle route (D7.3). Replay skips and boundary
//! status gaps are explicitly listed above; the full repository's property labels
//! have not been recertified by this binding audit (D7.4 remains incomplete).
//! Cargo.toml retains only libm and no dev-dependencies; src/lib.rs forbids unsafe,
//! core code contains no allocating types, and all transcendentals use libm, including
//! grin_medium's direct calls. The gate checks default/no-default host tests and the
//! microcontroller build (D7.6). No fixtures, generators, dependencies or core code
//! were changed by this binding audit.

#[cfg(test)]
mod common;

use common::{abcd, args, complex, eps, field, matrices, matrix, num, opt, ray, waist, within};
use ricemath_paraxial::{
    Error, Float, beam_radius, cardinal_points, cavity_waist, compose, curved_interface,
    curved_mirror, determinant, divergence_half_angle, g_parameter, gouy_phase,
    gouy_phase_one_pass, mirror_spot_radii, propagation, rayleigh_range, surface_seidel,
    system_matrix, thick_lens_focal_length, thick_lens_matrix, thin_lens, thin_lens_image,
    trace_ray, transform_q, waist_after_system, waist_from_beam, wavefront_curvature,
};

fn call<T: Float>(name: &str, v: &str, a: &[T]) -> Result<T, Error> {
    let w = |w: ricemath_paraxial::Waist<T>| {
        field(v, &[("radius", w.radius), ("position", w.position)])
    };
    match name {
        "propagation" => propagation(a[0]).map(|m| field(v, &abcd(m))),
        "thin_lens" => thin_lens(a[0]).map(|m| field(v, &abcd(m))),
        "curved_mirror" => curved_mirror(a[0]).map(|m| field(v, &abcd(m))),
        "curved_interface" => curved_interface(a[0], a[1], a[2]).map(|m| field(v, &abcd(m))),
        "compose" => compose(matrix(&a[0..4]), matrix(&a[4..8])).map(|m| field(v, &abcd(m))),
        "system_matrix" => system_matrix(&matrices(a)).map(|m| field(v, &abcd(m))),
        "trace_ray" => trace_ray(matrix(&a[0..4]), ray(&a[4..6]))
            .map(|r| field(v, &[("height", r.height), ("slope", r.slope)])),
        "determinant" => determinant(matrix(&a[0..4])),
        "rayleigh_range" => rayleigh_range(a[0], a[1], a[2]),
        "beam_radius" => beam_radius(a[0], a[1], a[2]),
        "wavefront_curvature" => wavefront_curvature(a[0], a[1]),
        "gouy_phase" => gouy_phase(a[0], a[1]),
        "divergence_half_angle" => divergence_half_angle(a[0], a[1], a[2]),
        "waist_from_beam" => waist_from_beam(a[0], a[1], a[2], a[3]).map(w),
        "transform_q" => transform_q(matrix(&a[0..4]), complex(&a[4..6]))
            .map(|z| field(v, &[("re", z.re), ("im", z.im)])),
        "waist_after_system" => {
            waist_after_system(matrix(&a[0..4]), waist(&a[4..6]), a[6], a[7], a[8]).map(w)
        }
        "g_parameter" => g_parameter(a[0], a[1]),
        "cavity_waist" => cavity_waist(a[0], a[1], a[2], a[3]).map(w),
        "mirror_spot_radii" => mirror_spot_radii(a[0], a[1], a[2], a[3])
            .map(|(w1, w2)| field(v, &[("mirror_1", w1), ("mirror_2", w2)])),
        "gouy_phase_one_pass" => gouy_phase_one_pass(a[0], a[1], a[2]),
        "thick_lens_matrix" => {
            thick_lens_matrix(a[0], a[1], a[2], a[3], a[4]).map(|m| field(v, &abcd(m)))
        }
        "thick_lens_focal_length" => thick_lens_focal_length(a[0], a[1], a[2], a[3], a[4]),
        "thin_lens_image" => thin_lens_image(a[0], a[1]).map(|i| {
            field(
                v,
                &[("distance", i.distance), ("magnification", i.magnification)],
            )
        }),
        "cardinal_points" => cardinal_points(matrix(&a[0..4]), a[4], a[5]).map(|c| {
            field(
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
        }),
        "surface_seidel" => {
            surface_seidel(a[0], a[1], a[2], ray(&a[3..5]), ray(&a[5..7])).map(|s| {
                field(
                    v,
                    &[
                        ("spherical", s.spherical),
                        ("coma", s.coma),
                        ("astigmatism", s.astigmatism),
                        ("petzval", s.petzval),
                        ("distortion", s.distortion),
                    ],
                )
            })
        }
        _ => panic!("unknown function {name}"),
    }
}

/// Replays the rows of one type of the generated file; returns the failures and the row count.
fn fresh<T: Float>(kind: &str, only: Option<&str>) -> (Vec<String>, usize) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next().expect("column line");
    let (mut failures, mut n) = (Vec::new(), 0);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        // columns: type function variant args error o scale k x
        if f[0] != kind || only.is_some_and(|o| o != f[1]) {
            continue;
        }
        n += 1;
        let a = args::<T>(f[3]);
        let at = format!("{kind} {} {} {}", f[1], f[2], f[3]);
        let got = call::<T>(f[1], f[2], &a);
        if f[4] != "-" {
            let ok = match f[4].strip_prefix("InvalidInput:") {
                Some(name) => {
                    matches!(&got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
                }
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {}, got {got:?}", f[4]));
            }
            continue;
        }
        let (o, bound) = (num(f[5]), num(f[7]) * eps::<T>() * num(f[6]));
        match got {
            Err(e) => failures.push(format!("{at}: expected {o:e}, got the error {e:?}")),
            Ok(y) => {
                let y = y.to_f64();
                if !within((y - o).abs(), bound) {
                    failures.push(format!(
                        "{at}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
                    ));
                }
                if let Some(x) = opt(f[8]) {
                    if !within((y - x).abs(), bound + (x - o).abs()) {
                        failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
                    }
                }
            }
        }
    }
    (failures, n)
}

fn replay_all<T: Float>(kind: &str) {
    let (failures, n) = fresh::<T>(kind, None);
    assert!(n > 300, "{kind}: only {n} rows");
    common::finish(&format!("fresh points {kind}"), &failures);
}

#[test]
fn fresh_points_f64() {
    replay_all::<f64>("f64");
}

#[test]
fn fresh_points_f32() {
    replay_all::<f32>("f32");
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    let fx = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/values.tsv"
    ))
    .unwrap();
    let fx32 = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/values_f32.tsv"
    ))
    .unwrap();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py 2"));
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let hay = if f[0] == "f32" { &fx32 } else { &fx };
        let key = format!("{}\t{}\t{}\t", f[1], f[2], f[3]);
        assert!(
            !hay.contains(&key) && !hay.contains(&format!("{}\t-\t{}\t", f[1], f[3])),
            "{l}"
        );
    }
}

#[test]
fn error_variants_of_bad_inputs() {
    let nan = f64::NAN;
    assert!(matches!(
        thin_lens(0.0_f64),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(propagation(nan), Err(Error::InvalidInput { .. })));
    assert!(matches!(
        rayleigh_range(1.0_f64, 0.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        g_parameter(-1.0_f64, 0.5),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(thin_lens(nan), Err(Error::InvalidInput { .. })));
}
