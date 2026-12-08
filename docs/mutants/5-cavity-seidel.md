Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/cavity.rs line 271 (gouy_phase_one_pass), col 26 | `<` to `<=` | `terms` (src/cavity.rs line 90) accepts a zero `g1` only in the confocal case, where `g2` is also zero, so `p` is zero, `q` is one, and `atan2(1, +0)` and `atan2(1, -0)` are both pi/2. |
| src/cavity.rs line 348 (round_trip_gouy), col 15 | `>` to `>=` | `round_trip_stability` (src/cavity.rs line 292) returns an error when `m.b.abs() <= 0`, so `m.b` is not zero of either sign at this comparison. |
| src/seidel.rs line 310 (thin_lens_seidel), col 23 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4 in `f32` and `f64`, the only types of the sealed `Float` trait. |

These are the three mutants of `2-cavity-seidel.md`, `3-cavity-seidel.md` and
`4-cavity-seidel.md`, with the same result. This row adds no test file, because no test can fail
for an equivalent mutant, and `tests/mutants_4_cavity_seidel.rs` already checks the three
boundaries.

Check: `cargo mutants` did not run (the command needed an approval that was not given). The three
changes were made by hand, together, one in each of three functions; `cargo test --offline`
reported no failure; the changes were then undone.
