Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/cavity.rs line 271 (gouy_phase_one_pass), col 26 | `<` to `<=` | `terms` (src/cavity.rs line 90) accepts `g1 == 0` only in the confocal case `g1 = g2 = +0`, where `p = +0` and `q = 1`, so `root` is zero and `atan2(1, +0)` and `atan2(1, -0)` both return pi/2. |
| src/cavity.rs line 348 (round_trip_gouy), col 15 | `>` to `>=` | `round_trip_stability` (src/cavity.rs line 292) returns `Error::NoValue` when `m.b.abs() <= 0`, so `m.b` is never zero of either sign at this comparison. |
| src/seidel.rs line 310 (thin_lens_seidel), col 23 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` both give exactly 4 in every binary float format. |

Method: `cargo mutants` could not run in this session (the command needed an approval that
was not given), so each mutation was made by hand at the line above, the tests ran with no
failure, and the change was undone. `tests/mutants_4_cavity_seidel.rs` pins the behaviour at
each boundary: the confocal phase bits at five dyadic lengths and the error when only `g1` is
zero, the error at `B = ±0` and both sign branches at the smallest subnormal `B` with half
trace 1/2, and an exact spherical sum of an index-three lens.
