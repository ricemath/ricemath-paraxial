Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/cavity.rs:271 `gouy_phase_one_pass` | `<` to `<=` in `t.g1 < T::ZERO` | `g1 == 0` is accepted only when `g2 == 0` too (confocal, `p = 0`), so `root` is zero and `atan2(sqrt(q), +0)` and `atan2(sqrt(q), -0)` both give pi/2 with the same bits. |
| src/cavity.rs:348 `round_trip_gouy` | `>` to `>=` in `m.b > T::ZERO` | `round_trip_stability` returns `NoValue` when `b` is zero, so the comparison never sees `b == 0`. |
| src/seidel.rs:310 `thin_lens_seidel` | `*` to `+` in `T::TWO * T::TWO` | The constants `2 * 2` and `2 + 2` are both exactly 4 in every float format. |
