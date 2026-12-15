//! Batch benchmark without a harness crate. Run: `cargo bench --offline --locked -j 2 --bench batch`
//! and repeat with `--features simd`. Each row is one function and one size.
//! Columns: nanoseconds per element for a scalar loop and for the batch call, and the batch kernel name.

use core::hint::black_box;
use ricemath_paraxial::{
    BatchError, Error, batch_kernel, divergence_half_angle, divergence_half_angle_batch,
    rayleigh_range, rayleigh_range_batch,
};
use std::io::Write;
use std::time::Instant;

type Scalar = fn(f64, f64, f64) -> Result<f64, Error>;
type Batch = fn(&[f64], &[f64], &[f64], &mut [Result<f64, Error>]) -> Result<(), BatchError>;

const SIZES: [u32; 3] = [64, 1_000, 100_000];
const TARGET_ELEMENTS: u32 = 20_000_000;

/// Nanoseconds per element of `run`, which handles `n` elements, as the best of five timings.
fn per_element(n: u32, mut run: impl FnMut()) -> f64 {
    let reps = (TARGET_ELEMENTS / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        best = best.min(ns / (f64::from(reps) * f64::from(n)));
    }
    best
}

fn main() {
    let mut out = std::io::stdout().lock();
    let cases: [(&str, Scalar, Batch); 2] = [
        ("rayleigh_range", rayleigh_range, rayleigh_range_batch),
        (
            "divergence_half_angle",
            divergence_half_angle,
            divergence_half_angle_batch,
        ),
    ];
    let _ = writeln!(
        out,
        "| function | n | scalar loop ns/elem | batch ns/elem | kernel |"
    );
    let _ = writeln!(out, "| --- | --- | --- | --- | --- |");
    for (name, scalar, batch) in cases {
        for n in SIZES {
            let len = usize::try_from(n).unwrap_or(0);
            let w: Vec<f64> = (0..n).map(|i| 1e-3 + f64::from(i) * 1e-8).collect();
            let l = vec![1e-6_f64; len];
            let idx = vec![1.0_f64; len];
            let mut res = vec![Ok(0.0_f64); len];
            let loop_ns = per_element(n, || {
                for (((r, &a), &b), &c) in res.iter_mut().zip(&w).zip(&l).zip(&idx) {
                    *r = scalar(black_box(a), black_box(b), black_box(c));
                }
                black_box(&res);
            });
            let batch_ns = per_element(n, || {
                let _ = batch(black_box(&w), black_box(&l), black_box(&idx), &mut res);
                black_box(&res);
            });
            let _ = writeln!(
                out,
                "| {name} | {n} | {loop_ns:.2} | {batch_ns:.2} | {} |",
                batch_kernel()
            );
        }
    }
}
