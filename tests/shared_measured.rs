//! The measured value of `ricemath-core` is the input type of the `_u` functions of this library.
use ricemath_paraxial::lens::thin_lens_image;
use ricemath_paraxial::lens_u::thin_lens_image_u;
use ricemath_paraxial::uncertain::{Fraction, UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let f = num_core::measured::Measured::new(0.1_f64, 0.001).unwrap();
    let d = num_core::measured::Measured::exact(0.3_f64);
    let out = thin_lens_image_u(f, d).unwrap();
    let plain = thin_lens_image(0.1_f64, 0.3).unwrap();
    assert_eq!(out[0].unwrap().value.to_bits(), plain[0].to_bits());
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    let m = num_core::measured::Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap()).unwrap();
    assert_eq!((m.value(), m.std_dev()), (0.25, 0.0));
    assert!(thin_lens_image_u(m, num_core::measured::Measured::exact(1.0)).is_ok());
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    fn make() -> Result<(), UncertainError> {
        num_core::measured::Measured::new(1.0_f64, -1.0)?;
        Ok(())
    }
    let e = make().unwrap_err();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    assert!(matches!(e, UncertainError::BadStdDev { input: "" }));
}
