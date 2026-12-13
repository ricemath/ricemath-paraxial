Counts: 3 mutants not caught before this row, 0 killed by this row, 3 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/cavity.rs, `gouy_phase_one_pass`, `t.g1 < T::ZERO` | `<` to `<=` | `g1 == 0` passes `terms` only when confocal (`p = 0` fails `p > 0`), where `root = sqrt(0) = 0`, so `signed` is `+0` or `-0` and `atan2(sqrt(q), ±0)` is `pi/2` in both cases. |
| src/cavity.rs, `round_trip_gouy`, `m.b > T::ZERO` | `>` to `>=` | `round_trip_stability` returns `NoValue` when `b.abs() <= 0`, so `b == 0` never reaches the comparison. |
| src/seidel.rs, `thin_lens_seidel`, `let four = T::TWO * T::TWO` | `*` to `+` | `2 * 2` and `2 + 2` are both exactly 4 in binary floating point. |
