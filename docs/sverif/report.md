# SVERIF report: recheck after the last fixes

Recheck date: 2026-12-31. Reviewed base: `721715f45dd70fe017476e6fc35b799dcee54db4`.
This report supersedes the earlier recheck narratives. The statement inventory is
`docs/sverif/dod.md`; the per-spec tolerance and route audit is
[repair-audit.md](repair-audit.md). Implementation code and reference fixtures are unchanged.

## Findings

- F1 (grade B, partially closed): fresh extension coverage and all D4 properties
  pass in the focused SVERIF target. D2.19's independent X audit recomputes
  2,357 kept, 62 dropped and 484 unavailable decisions. Both X regression tests
  pass. Remaining source limits D1.22/D2.18 are open: no authorized upstream
  optics source copy is supplied, and PROVENANCE.md records rayoptics as not read.
  Numpy comparisons cannot establish upstream API coverage. No unavailable
  source was read, run or downloaded.
- F2 (previously grade B, closed): the last open XLL documentation defect is closed by
  `docs/excel-xll.md:67`, which explicitly maps NULL_POINTER, PANIC and
  UNKNOWN_ERROR to `#VALUE!`. Runtime decoder recheck is recorded below.
  Deferred binding extensions remain explicitly unavailable surfaces rather
  than failed numerical functions. Earlier binding evidence in the table is
  retained with the distinction between synthetic decoding and panic injection.
- F3 (previously grade B, closed for its statement coverage): SVERIF tests
  D2.17, D3.17/D3.18/D3.20 and D3.23-D3.26 pass, including both precisions.
  Nonfinite `stop_shift_seidel` sums still return the spec-required NoValue;
  the tests explicitly assert this exception and argument precedence.
- F4 (grade B, open): PLAN.md adjustment 2 and its later list still call
  implemented system/stop-shift and thin-lens Seidel relations, M2/mode phases,
  chromatic relations, real tracing and round-trip analysis later work. The
  extension crosswalk closes D1.23, but does not repair that stale plan text.
  The task forbids code repairs and the standing rule protects the plan.
- F5 (grade B, open limit; D7.3): the existing property bounds include 1e-13
  and 1e-5 in `tests/beam.rs`, 4096 epsilon in `tests/grin_power.rs`, 128
  epsilon in `tests/thin_lens_seidel.rs`, and 256 epsilon in the fresh helper.
  Specs and headers support replay bounds, but no supplied derivation/history
  proves every property bound was chosen before examining crate errors.
  Passing tests cannot recreate that history. No bound was changed.
- F6 (grade B, open source/provenance limit; D7.2 and part of D2.18):
  `tools/oracle/gen_grin_power.py:14` imports `scipy.linalg.expm`; the joined
  provenance register has no SciPy entry. The spec and generated header disclose
  the dependency. No authorized SciPy source/licence evidence is supplied here;
  the generator was inspected, not executed. Base-route X auditing imports only
  the authorized mpmath/numpy route. No new source use is claimed.
- F7 (grade B, open execution limit; D7.7): the current full gate is reserved
  for merge tests by the run instructions. Earlier GATE GREEN statements refer
  to earlier heads and do not certify this base or these documentation edits.
  The inventory structure is checked separately; the full-gate result is pending.

The lowest open grade is B (F1, F4, F5, F6 and F7); none is assigned a lower
numerical grade solely for a pending binding surface. Grade A is not established.

## Commands rechecked

- `nice -n 10 mw-test --full tests/sverif_audit.rs tests/sverif.rs`: exit 0;
  SVERIF 40 passed, loader regression target 2 passed, zero failed or ignored.
- `nice -n 10 python3 -I tools/sverif/audit_x.py`: exit 0;
  `X omission audit: ok {'kept': 2357, 'dropped': 62, 'unavailable': 484}`.
- `python3 -I -c 'import mpmath, numpy; print(mpmath.__version__, numpy.__version__)'`:
  1.3.0 / 2.3.5. No fallback interpreter was needed. Existing fixture headers
  retain their original versions; pinned-version regeneration is not claimed.

- `nice -n 10 mw-test --full tests/matrix.rs tests/gaussian.rs tests/beam.rs tests/cavity.rs tests/lens.rs tests/cardinal.rs tests/seidel.rs tests/mode_matching.rs tests/system_image.rs tests/round_trip.rs tests/m2_beam.rs tests/chromatic.rs tests/grin_power.rs tests/real_ray.rs tests/system_seidel.rs tests/thin_lens_seidel.rs tests/replay_guard.rs`:
  exit 0; all 17 selected targets passed. The first attempt also named
  `capi/tests/replay.rs`; mw-test selected it in the wrong default package and
  failed before collection. The separate package command below supplies that proof.
- `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-paraxial-capi --test replay`:
  16 passed, zero failed/ignored, including both null-pointer sweeps and rare-status decoding.
- `nice -n 10 cargo test --offline --locked -j 2 --no-default-features --test sverif`:
  40 passed, zero failed/ignored. This rechecks no_std configuration on the host.
- `nice -n 10 cargo test --offline --locked -j 2 --doc grin_medium`, then the
  same command with `matrix_power` and `abbe_number`: each gives 3 passed,
  zero failed/ignored, including the repaired scalar example and its measured forms.
  The scalar Units/Precision sections were read against their implementations:
  GRIN sin/cos evaluate through f64 libm and round; power/Abbe arithmetic uses the caller type.
- In `go/`, `nice -n 10 go test -count=1 -run '^TestReplayErrorRowsReasonAndOrder$' ./...`:
  exit 0; numerical reason/order target passed. The cgo package was not enabled
  in this command; it is not evidence for its rare-status test.
- `python3 -I tools/check_fixtures.py`: 5 manifest files match.
- `python3 -I tools/check_specs.py`: 18 specs, 57 functions, 57 implemented,
  all consistent. These counts exceed the original 16-spec numerical audit;
  no coverage of newer APIs is inferred from the older SVERIF rows.
- `python3 -I tools/lint/check_fn_docs.py`: `public function rustdoc sections: ok`.
- DOD structure: a Python assertion on numbered table rows and line count gives
  `DOD structure: 117 unique rows, 131 lines: ok`. This checks the document part
  of D7.7 only. The full gate has not run in this recheck.
- `cargo-public-api` is absent from PATH. `cargo-llvm-cov` is installed but
  coverage execution is reserved for merge tests. Earlier SKIPPED tool claims
  are not treated as passing results.

The focused XLL decoder also passed: exit 0, `xll status decoder: OK`.
It checks INVALID_INPUT/NO_VALUE as `#NUM!` and all three rare statuses as
`#VALUE!`, each at positions 0, 1, 2 and 7, plus a successful numeric result.
This independently confirms the repaired sentence in `docs/excel-xll.md:67`.
Commands (Wine used a caller-supplied writable runtime, with debug output disabled):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release   -p ricemath-paraxial-capi --target x86_64-pc-windows-gnu
nice -n 10 cargo rustc --offline --locked -j 2 --release   --target x86_64-pc-windows-gnu -p ricemath-paraxial-capi   --lib --crate-type staticlib -- --print native-static-libs
nice -n 10 x86_64-w64-mingw32-gcc -std=c11 -O2   -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow   -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2   -Wundef -Wnull-dereference -Wdouble-promotion -Wvla   -Icapi/include -Iexcel-xll/src -static-libgcc capi/tests/xll_status.c   target/x86_64-pc-windows-gnu/release/libricemath_paraxial_capi.a   -lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp -lsynchronization   -o target/sverif-recheck/xll_status.exe
nice -n 10 wine target/sverif-recheck/xll_status.exe
```

The first manual link used the gate's fallback native libraries and failed on
Windows synchronization symbols; its subsequent Wine invocation had no executable.
The successful retry used the actual native-static-libs reported by cargo rustc.
No link flags, checks or implementation files were changed in the repository.

## Table of statements

Unless a command is explicitly listed above or in the final recheck evidence,
unchanged yes rows retain earlier evidence; they do not claim a new full audit of
APIs added since the 16-spec DOD. SKIPPED means the required evidence is unavailable,
not a passing comparison. No Rust test is ignored.

| id | result | evidence |
|---|---|---|
| D1.1-D1.7 | yes | `tests/sverif.rs` calls every function of the first set for f32 and f64 |
| D1.8-D1.16 | yes | `call_extension` in `tests/sverif.rs` calls each extension function; test passes |
| D1.17 | yes | the 25 root imports compile in `tests/sverif.rs` |
| D1.18 | yes | f32 and f64 are used as `Float` in every replay |
| D1.19 | yes | `RayMatrix`, `Ray`, `Waist`, `Complex` built in `tests/sverif.rs` helpers |
| D1.20 | yes | `Error::InvalidInput {name,..}` and `Error::NoValue` matched in `fresh` |
| D1.21 | yes | stub grep finds nothing; every spec function name is a `pub fn` |
| D1.22 | SKIPPED | rechecked PROVENANCE.md: rayoptics explicitly not read; no authorized upstream API copy supplied (F1 limit) |
| D1.23 | yes | recheck 3 crosswalk: every present extension is identified, exclusions keep PLAN reasons; outdated PLAN.md "Later" text is F4 |
| D2.1-D2.7 | yes | fresh points, f64 and f32 |
| D2.8-D2.16 | yes | `extension_points_cover_each_function_and_are_fresh` passes |
| D2.17 | yes | `d2_17_unequal_indices_independent_trace`: independent slope and complex division, determinant, positive-z and mirror sign, both types |
| D2.18 | SKIPPED in part | base numpy route rechecked by audit_x.py; upstream/book comparisons unavailable, and GRIN SciPy source lacks provenance (F1/F6 limits) |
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
| D5.11 | yes | XLL rare-status documentation at docs/excel-xll.md:67 matches the focused decoder: xll status decoder: OK (exit 0); earlier binding replay audit and pending surfaces remain scoped as above |
| D5.12 | yes | audit explicitly records absent surfaces and extension functions as pending |
| D6.1 | yes | matrix_power and abbe_number docs have a Units section |
| D6.2 | yes | grin_medium and matrix_power examples are compiled doctests |
| D6.3 | yes | grin_medium, matrix_power and abbe_number docs have a Precision section |
| D6.4 | yes | read of src/lib.rs, src/types.rs, README (units, conventions) |
| D6.5 | yes | read of waist, cardinal, thin lens and cavity docs (sign conventions) |
| D6.6 | yes | PROVENANCE.md and spec citations disclose unread sources |
| D6.7 | yes | DOD extension crosswalk reconciles the original 16-spec surface; PLAN later wording remains F4. Current check_specs counts 18 specs / 57 implemented functions; src/lib.rs no longer claims 25 or 49 functions |
| D7.1 | yes | `tools/check_fixtures.py` passes for the manifest entries |
| D7.2 | no | rechecked gen_grin_power.py:14 imports scipy.linalg.expm and PROVENANCE.md has no SciPy entry; generator not executed; F6 source/provenance limit |
| D7.3 | no | rechecked historical property constants in beam/grin_power/thin_lens_seidel/sverif tests; no pre-measurement derivations supplied; F5 remains an explicit proof limit |
| D7.4 | yes | spec-named O/X/P tests and labels reviewed in repair-audit.md; no ignored Rust tests; packaged-source skips name their absent tool/file |
| D7.5 | yes | `fresh_points_are_not_fixture_rows` passes; header names script, date, mpmath |
| D7.6 | yes | Cargo.toml declares libm plus owner-approved num_core (AGENTS.md exception); core forbids unsafe by default; focused no-default-features SVERIF run listed below |
| D7.7 | SKIPPED in part | structure check passes: 117 unique D1-D7 rows, 131 lines; current full gate reserved for merge tests, no current GATE GREEN claim (F7) |


SVERIF: B 2026-12-31 721715f45dd70fe017476e6fc35b799dcee54db4
