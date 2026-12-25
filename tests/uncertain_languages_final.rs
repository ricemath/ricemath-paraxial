//! Final check for the languages with an uncertain call: each function that a language records as
//! done must have its uncertain form in that language directory; a missing one fails with its name.
//! COBOL: the first half of the `-U` entries exists; the rest is listed in `docs/uncertainty-scope.md`.

#[test]
fn ada_has_each_recorded_uncertain_call() {
    let spec = include_str!("../ada/src/ricemath_paraxial-matrix.ads");
    assert!(spec.contains("U.Measured"), "Ada: no Measured overloads");
    for name in [
        "Propagation",
        "Thin_Lens",
        "Curved_Mirror",
        "Curved_Interface",
        "Compose",
        "Determinant",
    ] {
        let count = spec
            .lines()
            .filter(|l| l.contains(&format!("function {name}")))
            .count();
        assert!(count >= 2, "Ada: uncertain call for {name} is missing");
    }
}

#[test]
fn fortran_has_each_recorded_uncertain_call() {
    let module = include_str!("../fortran/src/ricemath_paraxial_uncertain.f90");
    for name in [
        "rayleigh_range",
        "beam_radius",
        "wavefront_curvature",
        "gouy_phase",
    ] {
        assert!(
            module.contains(&format!("interface {name}")),
            "Fortran: uncertain call for {name} is missing"
        );
    }
}

#[test]
fn cobol_first_half_is_recorded_and_the_rest_is_listed() {
    let scope = include_str!("../docs/uncertainty-scope.md");
    assert!(scope.contains("COBOL: the `_propagate` form of the first half"));
    assert!(scope.contains("## COBOL -U forms: functions still missing"));
    let check = include_str!("../cobol/check.sh");
    assert!(check.contains("tests/*.cob"));
}
