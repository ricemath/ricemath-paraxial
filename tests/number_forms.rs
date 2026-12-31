//! Given exact inputs, number forms preserve exact arithmetic and plain error handling.

#[cfg(test)]
mod common;
#[path = "tool_present/mod.rs"]
mod tool_present;

use ricemath_paraxial::{self as optics, Error, ExactNumber, Fraction, Ray, Waist};

/// Given an integer at the exact limit, when converted, then only exactly held values succeed.
#[test]
fn integers_that_f64_cannot_hold_are_refused() {
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(
        limit.to_f64().unwrap().to_bits(),
        9_007_199_254_740_992.0_f64.to_bits()
    );
    assert!(9_007_199_254_740_993_i64.to_f64().is_none());
    assert!(u64::MAX.to_f64().is_none());
    assert_eq!(
        i32::MIN.to_f64().unwrap().to_bits(),
        (-2_147_483_648.0_f64).to_bits()
    );
    assert_eq!(7_u32.to_f64().unwrap().to_bits(), 7.0_f64.to_bits());
    assert_eq!(
        (1_i64, 3_i64).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert!((1_i64, 0_i64).to_f64().is_none());
}

fn run_tool(root: &std::path::Path, args: &[&str]) -> (bool, String) {
    let output = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    (output.status.success(), String::from_utf8(text).unwrap())
}

/// Given the form checker, when a function or cell is added, then it reports the required update.
#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    if !here.join("tools").is_dir() {
        eprintln!("SKIP: tools/ is not in the packaged crate");
        return;
    }
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = std::fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    std::fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    std::fs::write(&source, one).unwrap();
    assert!(run_tool(&root, &["--write", "a"]).0);
    assert_eq!(
        run_tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = run_tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(run_tool(&root, &["--write", "a"]).0);
    let (ok, message) = run_tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Given mixed integer widths and ratios, when evaluated, then rational results stay exact.
#[test]
fn rational_results_and_mixed_integer_inputs() {
    assert_eq!(
        optics::g_parameter_ratio(3_i32, (1, 6)),
        Ok(Fraction::new(1, 2).unwrap())
    );
    assert_eq!(
        optics::axial_colour_ratio(7_u64, 3_u32),
        Ok(Fraction::new(7, 3).unwrap())
    );
    assert_eq!(
        optics::abbe_number_ratio((3, 2), (7, 4), (5, 4)),
        Ok(Fraction::new(1, 1).unwrap())
    );
    assert_eq!(
        optics::wavefront_curvature_ratio(2_i64, -1_i32),
        Ok(Fraction::new(-1, 5).unwrap())
    );
    assert_eq!(
        optics::wavefront_curvature_ratio(2_i64, 0_i32),
        Ok(Fraction::new(0, 1).unwrap())
    );
}

/// Given invalid or overflowing exact inputs, when evaluated, then the call returns an error.
#[test]
fn exact_forms_validate_inputs_and_report_overflow() {
    assert!(matches!(
        optics::g_parameter_ratio((1, 0), 1),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        optics::g_parameter_ratio(0, 1),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        optics::abbe_number_ratio(1, 2, 2),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        optics::best_form_shape_ratio(1, 0),
        Err(Error::InvalidInput { .. })
    ));
    let max = Fraction::from_int(i128::MAX);
    assert!(matches!(
        optics::g_parameter_ratio(max, max),
        Err(Error::NoValue { .. })
    ));
}

/// Given rounded forms, when passed a nonrepresentable integer, then they reject it.
#[test]
fn rounded_forms_preserve_inputs_and_errors() {
    let big = 9_007_199_254_740_993_i64;
    assert!(matches!(
        optics::propagation_ratio(big),
        Err(Error::InvalidInput { .. })
    ));
    let expected = optics::rayleigh_range(0.001_f64, 0.000_001, 1.0).unwrap();
    assert_eq!(
        optics::rayleigh_range_ratio((1, 1000), (1, 1_000_000), 1)
            .unwrap()
            .to_bits(),
        expected.to_bits()
    );
    assert!(
        optics::waist_after_system_ratio(
            optics::propagation(0.5).unwrap(),
            Waist::new(0.001, 0.0),
            (1, 1_000_000),
            1,
            1
        )
        .is_ok()
    );
    assert!(optics::cardinal_points_ratio(optics::thin_lens(0.5).unwrap(), 1, 1).is_ok());
    assert!(optics::cavity_waist_ratio(1, 1, 1, (1, 1_000_000)).is_ok());
    assert!(
        optics::hermite_gauss_intensity_ratio(0, 0, 0, 0, 0, (1, 1000), (1, 1_000_000), 1).is_ok()
    );
}

/// Given a two-surface system, when ratio slices use caller workspace, then replay succeeds.
#[test]
fn system_seidel_slices_and_workspace() {
    let marginal = Ray::new(0.01, 0.0);
    let chief = Ray::new(0.0, 0.01);
    let exact = optics::system_seidel_ratio(
        &[(1, 50), (-1, 50)],
        &[(1, 1), (3, 2), (1, 1)],
        &[(1, 10)],
        marginal,
        chief,
        &mut [0.0; 6],
    )
    .unwrap();
    let plain =
        optics::seidel::system_seidel(&[0.02, -0.02], &[1.0, 1.5, 1.0], &[0.1], marginal, chief)
            .unwrap();
    assert_eq!(exact, plain);
    assert!(optics::system_seidel_ratio(&[0], &[1, 2], &[0], marginal, chief, &mut []).is_err());
    assert!(
        optics::system_seidel_ratio(&[0], &[1, 2], &[0], marginal, chief, &mut [0.0; 4]).is_err()
    );
}
