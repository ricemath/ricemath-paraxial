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
    match (got, want) {
        (Ok(got), Ok(want)) => assert_eq!(got.bits(), want.bits()),
        (Err(got), Err(want)) => assert_eq!(got, want),
        other => panic!("lane differs: {other:?}"),
    }
}

fn check<T: Bits>(name: &str, scalar: Scalar<T>, batch: Batch<T>) {
    // Given each oracle row; when batched; then O and X bounds still hold.
    let report = common::replay::<T, _>(name, |_, args| {
        let mut out = [Ok(T::ZERO)];
        assert!(batch(&args[0..1], &args[1..2], &args[2..3], &mut out).is_ok());
        same(out[0], scalar(args[0], args[1], args[2]));
        out[0]
    });
    assert!(report.rows > 0 && report.x_rows > 0 && report.error_rows > 0);
    let table = common::Table::read::<T>();
    for row in table
        .rows
        .iter()
        .filter(|r| r[table.col("function")] == name)
    {
        let args = common::args::<T>(&row[table.col("args")]);
        // Given each boundary count; when run; then every lane equals its scalar call.
        for count in [0, 1, 63, 64, 65, 200] {
            let a = vec![args[0]; count];
            let b = vec![args[1]; count];
            let c = vec![args[2]; count];
            let mut out = vec![Ok(T::ZERO); count];
            assert!(batch(&a, &b, &c, &mut out).is_ok());
            for got in out {
                same(got, scalar(args[0], args[1], args[2]));
            }
        }
    }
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
    lengths(batch);
}

fn lengths<T: Bits>(batch: Batch<T>) {
    // Given any wrong input or output length; when checked; then no output is written.
    for lengths in [
        [1, 2, 2, 2],
        [2, 1, 2, 2],
        [2, 2, 1, 2],
        [2, 2, 2, 1],
        [3, 2, 2, 2],
        [2, 3, 2, 2],
        [2, 2, 3, 2],
        [2, 2, 2, 3],
        [0, 2, 2, 2],
        [2, 0, 2, 2],
        [2, 2, 0, 2],
        [2, 2, 2, 0],
        [0, 1, 2, 3],
    ] {
        let [a, b, c, n] = lengths;
        let sentinel = Err(Error::NoValue {
            reason: "unchanged",
        });
        let mut out = vec![sentinel; n];
        let err = batch(
            &vec![T::ONE; a],
            &vec![T::ONE; b],
            &vec![T::ONE; c],
            &mut out,
        );
        let (name, actual) = if a != n {
            ("waist_radius", a)
        } else if b != n {
            ("wavelength", b)
        } else {
            ("index", c)
        };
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
    check::<f64>("rayleigh_range", rayleigh_range, rayleigh_range_batch);
    check::<f32>("rayleigh_range", rayleigh_range, rayleigh_range_batch);
    check::<f64>(
        "divergence_half_angle",
        divergence_half_angle,
        divergence_half_angle_batch,
    );
    check::<f32>(
        "divergence_half_angle",
        divergence_half_angle,
        divergence_half_angle_batch,
    );
    assert_eq!(batch_kernel(), "scalar");
}
