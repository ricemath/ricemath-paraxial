Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/cavity.rs line 271 (gouy_phase_one_pass), col 26 | `<` to `<=` | `terms` (src/cavity.rs line 90) accepts `g1 == 0` only in the confocal case `g1 = g2 = +0`, where `p = +0` and `q = 1`, so `root` is zero and `atan2(1, +0)` and `atan2(1, -0)` both return pi/2. |
| src/cavity.rs line 348 (round_trip_gouy), col 15 | `>` to `>=` | `round_trip_stability` returns `Error::NoValue` when `m.b.abs() <= 0` (and `check_matrix` rejects NaN), so `m.b` is never zero of either sign at this comparison. |
| src/seidel.rs line 310 (thin_lens_seidel), col 23 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` both give exactly 4 in every binary float format. |

Method: `cargo mutants` could not run in this session, so each mutation was made by hand at the
line above, `cargo test --offline` ran with no failure, and the change was undone.
`tests/mutants_3_cavity_seidel.rs` pins the observable behaviour next to each place: the
confocal phase bits at length 2, both g-sign branches of the one-pass phase, the sign branch of
`round_trip_gouy` at the smallest subnormal `B` with the error at `B = ±0`, and exact dyadic
spherical sums of an index-two lens.
