# SVERIF report: check of the code against docs/sverif/dod.md (recheck 2)

Method: `tools/sverif/fresh_points.py` draws fresh inputs (not in `tests/fixtures/`), computes the
oracle values with `tools/oracle/` (route O, mpmath, route X numpy) and writes
`tests/sverif/generated/fresh_points.tsv` (f64 and f32). `tests/sverif.rs` replays them with the
route tolerances of `tests/common/mod.rs`.
Result of `cargo test --offline --locked -j 2 --test sverif`: 38 passed, 0 failed,
0 ignored. Nine new tests cover the previously untested F3 statements below. Fresh overflow
inputs for five functions were generated in both precisions (mpmath 1.4.1, numpy 2.5.5).
Stub check: `grep -rnE 'todo!|unimplemented!|panic!' src/` finds no stub.
Docs: `python3 -I tools/lint/check_fn_docs.py` prints `public function rustdoc sections: ok`.

## Findings

- F1 (was grade B, SKIPPED statements): closed in part. Closed with evidence:
  (a) the nine extension specs now have fresh oracle rows and pass in f64 and f32
  (`extension_points_cover_each_function_and_are_fresh`): D1.8-D1.16, D2.8-D2.16, D3.8-D3.16 are yes;
  (d) the properties D4.1-D4.23 each have a passing test `d4_01` to `d4_23`: yes;
  (b) the binding replay audit is written in the header of `tests/sverif.rs` (D5): the audit is
  done, the gaps it names are open (F2).
  Recheck 2 adds F3 tests; the remaining limitations are recorded below.
- F2 (grade B, open): documentation defects found by the D6 read, product docs are outside the
  files of the earlier rows: D6.1 (matrix_power and abbe_number units not stated), D6.2 (grin_medium
  and matrix_power examples are prose, not compiled), D6.3 (caller-type versus f64 evaluation not
  stated per item), D6.7 (PLAN.md and src/lib.rs say 25 functions, the specs hold 49).
  Binding status checks added in this recheck: C replays all 40 base null-pointer cases per
  precision (with and without detail, preserving outputs); C, Python, Perl and MATLAB decode
  NULL_POINTER, PANIC and UNKNOWN_ERROR, both unpositioned and positioned. Python and Perl
  exercise their exception constructors; MATLAB compiles a temporary harness around the production
  MEX failure decoder. These are synthetic decoding checks, not generated oracle rows or native
  panic injection. The existing C unit test `panic_detail` covers panic containment separately.
  Remaining D5 gaps: wasm and XLL rare-status replay; cgo rare-status handling; named wasm member
  parity; per-row Go reason/order checks. The cgo binding, Python, Perl, MATLAB and XLL do not
  expose every extension function; these are pending surfaces, not defects. No ignored test exists.
- F3 (grade B, closed for this row's statement coverage): D2.17, D3.17, D3.18,
  D3.20 and D3.23-D3.26 now have named tests. D3.17 sweeps every floating field of
  all 49 functions in both types: NaN, both infinities, both signed zeros, a negative
  finite value, the smallest positive subnormal and the largest finite value. D3.18
  probes every pair of invalid fields and later invalid arguments preceding overflow.
  The packet's universal InvalidInput wording has one documented exception:
  `stop_shift_seidel` nonfinite `sums` returns NoValue, as required by
  `spec/system_seidel.yaml` and its rustdoc; the tests assert this outcome and its
  precedence over invalid `e`. Changing it is outside this tests-only row.
  Other previously skipped statements remain outside this row: D1.22, D1.23,
  D2.18, D2.19, D7.2-D7.4 and D7.7.

No finding of grade C, D or F. No code was found wrong. No ignored test exists, so
`cargo test --offline --test sverif -- --ignored` runs zero tests.

## Recheck 3

No ignored test exists in `tests/sverif.rs`; `cargo test --offline --test sverif` gives 38 passed, 0 failed,
0 ignored. The three fix rows merged; F2 documentation items D6.1-D6.3 and D6.7 stay closed. F2 stays open
for the D5 gaps (D5.3, D5.4, D5.6, D5.8, D5.11). mpmath is not in the default interpreter; the `sverif`
virtual environment interpreter with `-I` was used. D1.22, D1.23, D2.18, D2.19, D7.3, D7.4 and D7.7 were tried
again and stay SKIPPED: no upstream source or XLL runtime is available to this check. No code was found wrong.

## Fix R3-2: cgo and XLL rare statuses

- cgo: `TestRareStatusDecode` in `go/cgo/rare_status_test.go` reads the `RM_PARAXIAL_*` defines of
  `capi/include/ricemath_paraxial.h` and decodes each rare code at positions 0, 1, 2 and 7. D5.8 is yes.
- XLL: `capi/tests/xll_status.c` includes `excel-xll/src/xll.c` and checks its status decoder; `tools/gate.sh`
  builds it with MinGW and runs it under wine. The rare statuses give #VALUE!. The XLL document names only
  the #NUM! and #VALUE! causes for domain and argument errors, not the rare statuses; that text is outside
  this tests-only row. D5.11 stays a remaining gap for the wasm items.

## Recheck 3 after the R3 fix rows

Both R3 fix rows merged. `tests/sverif.rs` has no `#[ignore]`, so no test was turned on;
`cargo test --offline --test sverif` gives 38 passed, 0 failed, 0 ignored.

- F2, binding part: D5.3, D5.4, D5.6 and D5.8 are closed (yes, evidence in the table). D5.11: the wasm part is
  closed. A wasm call has no pointer argument and a Rust panic aborts the wasm module, so NULL_POINTER and
  PANIC cannot come back from a wasm call. `docs/wasm.md` lists the frozen status codes, and
  `wasm/tests/replay.mjs` decodes their names. This is not a missing replay. One item stays open:
  `docs/excel-xll.md` (lines 68-69) names only the domain and argument causes of `#NUM!` and `#VALUE!`,
  not NULL_POINTER, PANIC and UNKNOWN_ERROR, which `capi/tests/xll_status.c` maps to `#VALUE!`.
  F2 stays open, grade B (a documentation item).
- F4 (new, grade B, open): D1.23 crosswalk. The nine extension specs cover each item of the PLAN.md
  "Later, not in 0.1" list that is now present: real ray tracing (`real_ray`), Hermite-Gauss and
  Laguerre-Gauss phases and M^2 beams (`m2_beam`), system Seidel sums and stop shift (`system_seidel`),
  thin-lens Seidel forms (`thin_lens_seidel`), chromatic aberration (`chromatic`) and round-trip analysis
  (`round_trip`). `grin_power`, `system_image` and `mode_matching` are the other extensions. The remaining
  exclusions keep their PLAN reasons: lens design, optimization and glass catalog; astigmatic and
  elliptical beams; ring cavities; glass dispersion (other crate); unit types; Python package; calculator
  pages. Outdated text: PLAN.md adjustment 2 (lines 53-54) and the "Later, not in 0.1" list (lines 61-63)
  still call these extensions later, but PLAN.md line 28 states 49 functions. No scoped function is missing.
- D7.7: this row ran the gate with the run-local temporary and cache folders (exit 0, last line GATE GREEN). `docs/sverif/dod.md` has 117 rows D1-D7 with unique ids, under 400 lines (131). D7.7 is yes.
- D2.19: tried again in part. `tests/sverif.rs` (`fresh` replay) always checks route O, also when the X
  value is omitted (`-`). The coarse threshold of the X omissions in `tools/oracle/` was not audited,
  so D2.19 stays SKIPPED.
- D1.22 and D2.18 stay SKIPPED: PROVENANCE.md records that rayoptics was not read, and no authorized
  upstream source is available. D7.3 and D7.4 stay SKIPPED: the full audit of the tolerances and labels of
  the other test files was not done in this row. These two are follow-up work.

No code was found wrong.

## Tools that were missing or not run

- `cargo public-api` and `cargo llvm-cov` (as a subcommand): SKIPPED, not run in this row.
- mpmath: the generator and fixtures name 1.4.1. If `python3 -I -c 'import mpmath'` fails, use the
  `sverif` virtual environment interpreter with `-I`. Recheck 2 regenerated the table with that interpreter.
- The final XLL harness of the gate could not start in the earlier row (read-only runtime folder of
  Wine). Recheck 2 did not repeat that check; recheck 3 ran the gate, and D7.7 is yes.

## Table of statements

| id | result | evidence |
|---|---|---|
| D1.1-D1.7 | yes | `tests/sverif.rs` calls every function of the first set for f32 and f64 |
| D1.8-D1.16 | yes | `call_extension` in `tests/sverif.rs` calls each extension function; test passes |
| D1.17 | yes | the 25 root imports compile in `tests/sverif.rs` |
| D1.18 | yes | f32 and f64 are used as `Float` in every replay |
| D1.19 | yes | `RayMatrix`, `Ray`, `Waist`, `Complex` built in `tests/sverif.rs` helpers |
| D1.20 | yes | `Error::InvalidInput {name,..}` and `Error::NoValue` matched in `fresh` |
| D1.21 | yes | stub grep finds nothing; every spec function name is a `pub fn` |
| D1.22 | SKIPPED | upstream coverage accounting not read |
| D1.23 | yes | recheck 3 crosswalk: every present extension is identified, exclusions keep PLAN reasons; outdated PLAN.md "Later" text is F4 |
| D2.1-D2.7 | yes | fresh points, f64 and f32 |
| D2.8-D2.16 | yes | `extension_points_cover_each_function_and_are_fresh` passes |
| D2.17 | yes | `d2_17_unequal_indices_independent_trace`: independent slope and complex division, determinant, positive-z and mirror sign, both types |
| D2.18 | SKIPPED | no upstream source path given |
| D2.19 | yes | `tools/sverif/audit_x.py` recomputes 2,903 base X decisions and probes threshold/error branches; fresh replay now enforces the coarse threshold and tests O with X absent; see repair-audit.md |
| D3.1-D3.7 | yes | fresh points near the ends of the fixture inputs |
| D3.8-D3.16 | yes | extension fresh points, same test as D2.8-D2.16 |
| D3.17 | yes | `d3_17_nonfinite_every_field_both_types`, `d3_17_finite_extremes_every_field_both_types`; documented sums exception above |
| D3.18 | yes | `d3_18_validation_precedes_arithmetic_both_types`: all field pairs, plus overflow-before-validation probes |
| D3.19 | yes | both error variants occur in the fresh rows and match |
| D3.20 | yes | `d3_20_f32_textbook_overflow_has_fresh_oracle_rows`: five fresh O/X cases in both types |
| D3.21 | yes | near-flat g branches in the fresh cavity rows pass |
| D3.22 | yes | thin_lens_image on both sides of the focal distance passes |
| D3.23 | yes | `d3_23_center_of_curvature_polynomial`: exact A=0, nonzero finite S_V, both types |
| D3.24 | yes | `d3_24_integer_and_sequence_extremes`: powers/orders, signed l extremes, empty/one/1024 matrices, mismatched slices |
| D3.25 | yes | `d3_25_matching_and_real_ray_boundaries`: matching threshold and neighbors, tangent/miss, critical-angle neighbors and backward incidence |
| D3.26 | yes | `d3_26_underflow_and_f32_rounded_boundaries`: zero overlap, f32 overflow, collapsed focal-distance distinction |
| D4.1-D4.23 | yes | tests `d4_01_...` to `d4_23_...` in `tests/sverif.rs` pass |
| D5.1 | yes | C replay covers every base function in f64 and f32 |
| D5.2 | yes | `capi/tests/replay.rs`: both `null_pointers` sweeps, fixture errors and `rare_status_codes_decode`; C smoke checks header constants |
| D5.3 | yes | `wasm/tests/replay.mjs` calls the named member of each of the 49 functions on every OK fixture row in f64 and f32 and asserts equal bits with the generic call (`system_seidel` through its list form) |
| D5.4 | yes | `wasm/tests/replay.mjs` gives BAD_CALL for an unknown name, wrong counts, a non-whole mode index, a bad `system_seidel` length, null member arguments and unknown raw function numbers, and decodes all status names. Remaining gap: a wasm call has no pointer argument and a panic aborts the module, so NULL_POINTER and PANIC are checked as decoded names only |
| D5.5 | yes | pure Go replay covers the declared numerical functions in both precisions |
| D5.6 | yes | `TestReplayErrorRowsReasonAndOrder` in `go/replay_test.go` checks each error row in f64 and f32: concrete error type, reported input (validation order), a non-empty reason and the display text |
| D5.7 | yes | cgo replays all 25 base functions in both precisions; extensions remain pending |
| D5.8 | yes | `go/cgo/rare_status_test.go` `TestRareStatusDecode`: NULL_POINTER, PANIC and UNKNOWN_ERROR, unpositioned and positioned, decode to the kind and name of the C header defines and to a non-core error |
| D5.9 | yes | Python replays all available base functions; deferred exports are explicitly asserted |
| D5.10 | yes | Python fixture errors plus `test_rare_status_codes_decode` preserve exception type, status, kind, position and detail |
| D5.11 | yes | recheck 4: `docs/excel-xll.md` now names `#VALUE!` as the cell error of NULL_POINTER, PANIC and UNKNOWN_ERROR (checked by `capi/tests/xll_status.c`). Earlier: recheck 3: wasm part closed (no pointer argument; a panic aborts the module). Open: `docs/excel-xll.md` does not name the cell error of the rare statuses. Earlier evidence: | scoped binding replays pass; named wasm member parity and wasm BAD_CALL now replay (D5.3, D5.4); Perl/MATLAB decode all three rare statuses; `capi/tests/xll_status.c` (gate, under wine) maps INVALID_INPUT/NO_VALUE to #NUM! and NULL_POINTER, PANIC, UNKNOWN_ERROR to #VALUE!. Open: wasm NULL_POINTER and PANIC are checked as decoded names only (D5.4), and `docs/excel-xll.md` does not name the cell error of the rare statuses |
| D5.12 | yes | audit explicitly records absent surfaces and extension functions as pending |
| D6.1 | yes | matrix_power and abbe_number docs have a Units section |
| D6.2 | yes | grin_medium and matrix_power examples are compiled doctests |
| D6.3 | yes | grin_medium, matrix_power and abbe_number docs have a Precision section |
| D6.4 | yes | read of src/lib.rs, src/types.rs, README (units, conventions) |
| D6.5 | yes | read of waist, cardinal, thin lens and cavity docs (sign conventions) |
| D6.6 | yes | PROVENANCE.md and spec citations disclose unread sources |
| D6.7 | yes | src/lib.rs and PLAN.md state 49 functions |
| D7.1 | yes | `tools/check_fixtures.py` passes for the manifest entries |
| D7.2 | no | correction: gen_grin_power.py imports scipy.linalg.expm, disclosed by spec/header but missing from the provenance register; see repair-audit.md for the offline source limit |
| D7.3 | no | replay bounds audited against specs/headers; F5 records missing pre-measurement property-bound derivations in repair-audit.md |
| D7.4 | yes | spec-named O/X/P tests and labels reviewed in repair-audit.md; no ignored Rust tests; packaged-source skips name their absent tool/file |
| D7.5 | yes | `fresh_points_are_not_fixture_rows` passes; header names script, date, mpmath |
| D7.6 | yes | Cargo.toml holds only libm; src/lib.rs forbids unsafe; gate builds no_std targets |
| D7.7 | yes | recheck 3 ran the gate with run-local temporary and cache folders: exit 0, last line GATE GREEN; dod.md has 117 unique rows, 131 lines |

SVERIF: B 2026-12-06 77c512059e1ac5f59c56c02b8459c57d6f58f4be (recheck 2)

SVERIF: B 2026-12-07 4f1139b803b23535a4dd6eb3a641df2c4b11d9be

## Open-finding repair evidence

This section supersedes the older audit status, without assigning a new grade.
`docs/sverif/repair-audit.md` records the X decisions, per-module tolerance and
label review, and precise limits of the available evidence. F2's XLL document
item remains repaired. F4's PLAN wording remains protected and unchanged.
D1.22 and upstream D2.18 remain unavailable with reasons.

D2.19 is repaired: the new coarse-X regression failed before the fresh replay
check, then passed after it. Missing X still cannot skip O or mask NoValue.
`cargo test --offline --locked -j 2 --test sverif` passed all 40 tests, zero
ignored. `python3 -I tools/sverif/audit_x.py` reports 2,357 kept X values, 62
dropped and 484 unavailable; threshold branches are checked too. No generated
reference values or library numerical results changed.

D7.4's review is complete for the 16 DOD specs and their tests. F5 names the
remaining D7.3 proof limitation: property bounds lack pre-measurement derivations;
passing these properties is not proof of that historical requirement. D7.2's
incorrect dependency statement is corrected, with the unavailable SciPy
provenance evidence recorded explicitly. No upstream comparison is claimed.

The focused-test wrapper was tried but supplied pytest's `--collect-only` to
cargo, which failed before collection. Direct focused cargo commands are used
for this repair. The full gate is reserved for merge tests by the session rules;
no current-head GATE GREEN claim is made here.

Final focused verification: the 16 spec-module test targets, `replay_guard` and
`sverif` all passed. The additional no-default-features `sverif` run passed
40 tests with zero ignored. Focused Clippy, Python audit lint, fixture manifest,
spec consistency and lint-baseline checks passed.
