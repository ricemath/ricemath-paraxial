//! Given exact inputs, number forms preserve exact arithmetic and plain error handling.

#[cfg(test)]
mod common;

use ricemath_paraxial::{self as optics, Error, Fraction, Ray, Waist};

/// Given mixed integer widths and ratios, when evaluated, then rational results stay exact.
#[test]
fn rational_results_and_mixed_integer_inputs() {
    assert_eq!(
        optics::g_parameter_ratio(3_i32, (1, 6)),
        Fraction::new(1, 2).ok_or_else(error)
    );
    assert_eq!(
        optics::axial_colour_ratio(7_u64, 3_u32),
        Fraction::new(7, 3).ok_or_else(error)
    );
    assert_eq!(
        optics::abbe_number_ratio((3, 2), (7, 4), (5, 4)),
        Fraction::new(1, 1).ok_or_else(error)
    );
    assert_eq!(
        optics::wavefront_curvature_ratio(2_i64, -1_i32),
        Fraction::new(-1, 5).ok_or_else(error)
    );
    assert_eq!(
        optics::wavefront_curvature_ratio(2_i64, 0_i32),
        Fraction::new(0, 1).ok_or_else(error)
    );
}

fn error() -> Error {
    optics::axial_colour_ratio((1, 0), 1).unwrap_err()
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
    let expected = optics::rayleigh_range(0.001, 0.000_001, 1.0).unwrap();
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
