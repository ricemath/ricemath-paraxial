Not caught before this row: 23; killed by this row: 20; listed as equivalent: 3.

Kills are in `tests/mutants_1_beam_matrix.rs`. `cargo mutants` is not installed on the build machine, so each kill was reasoned from the code; the `grin_medium` one was also checked by hand (the changed operator made the test fail).

## Equivalent mutants

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| src/cavity.rs `gouy_phase_one_pass` (`t.g1 < 0`) | `<` to `<=` | `terms` accepts `g1 == 0` only when `g2 == 0` too (confocal), where `q == 1`; `atan2(1, +0)` and `atan2(1, -0)` are both pi/2. |
| src/cavity.rs `round_trip_gouy` (`m.b > 0`) | `>` to `>=` | `round_trip_stability` already returns `NoValue` for `B == 0`, so the comparison never sees `b == 0`. |
| src/seidel.rs `thin_lens_seidel` (`four = TWO * TWO`) | `*` to `+` | `2 + 2` and `2 * 2` are both exactly `4` in every float type. |

## Timeouts

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/matrix.rs `matrix_power` (`while remaining > 0`) | `>` to `>=` | No. `remaining` is `u32`, so `>= 0` is always true and the loop never ends for any `n != 1`. The real code is correct; no test can run this mutant, only a timeout detects it. |
| src/matrix.rs `matrix_power` (`while remaining > 0`) | `>` to `==` | Not an endless loop for `n >= 1` (the loop is skipped and the identity returns), but for `n = 0` the loop never ends because `remaining` stays 0. Detected by the timeout. |
