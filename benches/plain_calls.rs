//! Plain call timings: `cargo bench --offline --locked -j 2 --bench plain_calls`.
//! Explicit snapshot output: append `-- --snapshot`; this executable never writes files.

#[path = "../tests/data/plain_support.rs"]
mod plain_support;

use core::hint::black_box;
use ricemath_paraxial::{Error, beam_radius, divergence_half_angle, rayleigh_range};
use std::io::Write;
use std::time::Instant;

type Scalar = fn(f64, f64, f64) -> Result<f64, Error>;

fn main() {
    let mut out = std::io::stdout().lock();
    if std::env::args().any(|arg| arg == "--snapshot") {
        let _ = write!(out, "{}", plain_support::snapshot());
        return;
    }
    let cases: [(&str, Scalar, [f64; 3]); 3] = [
        ("rayleigh_range", rayleigh_range, [0.001, 1e-6, 1.0]),
        (
            "divergence_half_angle",
            divergence_half_angle,
            [0.001, 1e-6, 1.0],
        ),
        ("beam_radius", beam_radius, [0.001, 1.0, 0.5]),
    ];
    for (name, call, args) in cases {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            for _ in 0..1_000_000 {
                black_box(call(
                    black_box(args[0]),
                    black_box(args[1]),
                    black_box(args[2]),
                ))
                .ok();
            }
            best = best.min(start.elapsed().as_secs_f64() * 1e3);
        }
        let _ = writeln!(out, "{name}: {best:.3} ns/call");
    }
}
