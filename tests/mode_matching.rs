//! Gaussian mode coupling and matching: oracle replay (O, X) and q-law properties (P).
#[cfg(test)]
mod common;
use ricemath_paraxial::beam::{mode_matching_distances, mode_overlap};
use ricemath_paraxial::{Complex, Error, Float, Waist, propagation, thin_lens, system_matrix, waist_after_system};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with(#)) {
        let cells: Vec<_> = line.split(t).collect();
        let [function, _, input, error, oracle, scale, k, independent] = cells.as_slice() else { panic!("{line}") };
        let parse = |s: &str| T::from_f64(s.parse().unwrap());
        let args: Vec<_> = input.split(
