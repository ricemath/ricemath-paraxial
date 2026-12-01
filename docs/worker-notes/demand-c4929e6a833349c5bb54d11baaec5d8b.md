Implement caller-matrix round-trip cavity analysis within the assigned file set.
Generate independent high-precision and numpy oracle data, then prove new tests fail before implementation.
Check f32/f64 replay, cavity and fixed-point properties, and the full project gate.
Keep existing fixtures, shared modules, dependencies and plan unchanged.
Read plan, existing cavity APIs and gate; CodeGraph reports the correct checkout but zero indexed files. Use direct reads. Gouy branch [0, 2 pi) preserves twice the existing one-pass phase.
Wrote replay and property tests before implementation. The specified oracle interpreter is absent and system Python lacks mpmath; checking locally cached packages without network access.
Focused test failed with missing round-trip functions as expected. Added implementation and spec; locating Python 3.13 for cached numpy, then finishing generator lint and replay counts.
Generated both datasets using local cached Python 3.13, mpmath and numpy; generator passes ruff. Replay exposes expected f32 marginal rounding and a fixed-point property tolerance needing input-conditioning scale; two-mirror properties pass.
Full gate ended GATE GREEN, including clippy, all tests, docs, validation-report comparison and embedded no_std build. Rechecked base-without-row failure with generated data present; only missing APIs caused failure. Final cleanup keeps code under the row line budget.
Final audit aligned the complex q condition scale with PLAN C8 (same norm bound for both fields); regenerated data using isolated Python. All files remain within the authorized set plus this required run record.
Complete: final gate ended GATE GREEN; f64 78 rows/18 errors and f32 74 rows/30 errors pass in both modes. Scope verified against the original base: six task files and this required note only; no protected file changed.
