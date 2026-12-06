Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/cavity.rs line 271 (gouy_phase_one_pass), col 26 | `<` to `<=` | `g1 == 0` makes `p = g1 * g2` zero, so `root` is a signed zero and `atan2(q.sqrt(), ±0)` returns pi/2 for both signs; the confocal case gives the same bits. |
| src/cavity.rs line 348 (round_trip_gouy), col 15 | `>` to `>=` | `b == 0` already returns `Error::NoValue` from `round_trip_stability`, so the comparison never sees zero. |
| src/seidel.rs line 310 (thin_lens_seidel), col 23 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4 in every binary float. |
