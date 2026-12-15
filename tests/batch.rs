//! Given beam inputs, batch lanes preserve scalar bits and errors without partial length writes.

#[cfg(test)]
mod common;

use ricemath_paraxial::{
    BatchError, Error, Float, batch_kernel, divergence_half_angle, divergence_half_angle_batch,
    rayleigh_range, rayleigh_range_batch,
};

type Scalar<T> = fn(T, T, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn same<T: Bits>(got: Result<T, Error>, want: Result<T, Error>) {
    assert_eq!(got.map(T::bits), want.map(T::bits));
}

fn check<T: Bits>(name: &str, scalar: Scalar<T>, batch: Batch<T>) {
    // Given each oracle row; when batched; then O and X bounds still hold.
    let report = common::replay::<T, _>(name, |_, args| {
        let mut result = Ok(T::ZERO);
        for count in [0, 1, 63, 64, 65, 200] {
            let [a, b, c] = [args[0], args[1], args[2]].map(|v| vec![v; count]);
            let mut out = vec![Ok(T::ZERO); count];
            assert!(batch(&a, &b, &c, &mut out).is_ok());
            for got in out {
                same(got, scalar(args[0], args[1], args[2]));
                result = got;
            }
        }
        result
    });
    assert!(report.rows > 0 && report.x_rows > 0 && report.error_rows > 0);
    // Given one bad lane at a chunk edge; when run; then neighbours still succeed.
    for bad in [T::NAN, T::INFINITY, -T::ONE] {
        for position in [0, 63, 64, 199] {
            for argument in 0..3 {
                let mut inputs = [vec![T::ONE; 200], vec![T::ONE; 200], vec![T::ONE; 200]];
                inputs[argument][position] = bad;
                let [a, b, c] = inputs;
                let mut out = vec![Ok(T::ZERO); 200];
                assert!(batch(&a, &b, &c, &mut out).is_ok());
                for (((got, a), b), c) in out.into_iter().zip(a).zip(b).zip(c) {
                    same(got, scalar(a, b, c));
                }
            }
        }
    }
    // Given mixed magnitudes and domain errors, when vector widths and tails vary,
    // then every lane keeps scalar bits and argument validation order.
    let values = [
        T::ZERO,
        -T::ZERO,
        T::ONE,
        T::MAX,
        T::MIN_POSITIVE,
        T::MIN_POSITIVE * T::EPSILON,
        T::NAN,
        T::NEG_INFINITY,
        T::from_f64(0.0037),
        T::from_f64(1e-6),
        -T::ONE,
    ];
    for count in 0..=33 {
        let inputs: [Vec<T>; 3] = core::array::from_fn(|argument| {
            (0..count)
                .map(|i| values[(i * (argument + 1) + argument) % values.len()])
                .collect()
        });
        let [a, b, c] = inputs;
        let mut out = vec![Ok(T::ZERO); count];
        assert!(batch(&a, &b, &c, &mut out).is_ok());
        for (((got, a), b), c) in out.into_iter().zip(a).zip(b).zip(c) {
            same(got, scalar(a, b, c));
        }
    }
    lengths(batch);
}

fn lengths<T: Bits>(batch: Batch<T>) {
    // Given any wrong input or output length; when checked; then no output is written.
    for lengths in [
        [0, 2, 2, 2],
        [2, 0, 2, 2],
        [2, 2, 0, 2],
        [2, 2, 2, 0],
        [1, 2, 2, 2],
        [2, 1, 2, 2],
        [2, 2, 1, 2],
        [2, 2, 2, 1],
        [3, 2, 2, 2],
        [2, 3, 2, 2],
        [2, 2, 3, 2],
        [2, 2, 2, 3],
        [0, 1, 2, 3],
    ] {
        let [a, b, c, n] = lengths;
        let sentinel = Err(Error::NoValue {
            reason: "unchanged",
        });
        let mut out = vec![sentinel; n];
        let [a, b, c] = [a, b, c].map(|len| vec![T::ONE; len]);
        let err = batch(&a, &b, &c, &mut out);
        let (name, actual) = ["waist_radius", "wavelength", "index"]
            .into_iter()
            .zip([a.len(), b.len(), c.len()])
            .find(|(_, len)| *len != n)
            .unwrap();
        assert_eq!(
            err,
            Err(BatchError::LengthMismatch {
                name,
                expected: n,
                actual
            })
        );
        for got in out {
            same(got, sentinel);
        }
    }
}

#[test]
fn fixture_bits_errors_lengths_and_boundaries() {
    check_beams::<f64>();
    check_beams::<f32>();
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let mut expected = expected;
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2")
        && std::env::var_os("RICEMATH_PARAXIAL_FORCE_SCALAR").is_none()
    {
        expected = "avx2";
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let mut expected = expected;
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if !cfg!(feature = "std") || std::env::var_os("RICEMATH_PARAXIAL_FORCE_SCALAR").is_none() {
        expected = "neon";
    }
    assert_eq!(batch_kernel(), expected);
}

fn check_beams<T: Bits>() {
    check::<T>("rayleigh_range", rayleigh_range, rayleigh_range_batch);
    check::<T>(
        "divergence_half_angle",
        divergence_half_angle,
        divergence_half_angle_batch,
    );
}

// Not for aarch64: under the emulator the test binary cannot start itself.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[test]
fn forced_scalar_replays_batch_cases() {
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "fixture_bits_errors_lengths_and_boundaries"])
        .env("RICEMATH_PARAXIAL_FORCE_SCALAR", "1")
        .status()
        .unwrap();
    assert!(status.success());
}
