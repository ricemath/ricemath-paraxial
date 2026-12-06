# SVERIF report: check of the code against docs/sverif/dod.md

Method: `tools/sverif/fresh_points.py` draws fresh inputs (not in `tests/fixtures/`) for the 25
functions of the first set, computes the oracle values with `tools/oracle/` (route O, mpmath,
route X numpy) and writes `tests/sverif/generated/fresh_points.tsv` (640 rows, f64 and f32). The
test file `tests/sverif.rs` replays them with the route tolerances of `tests/common/mod.rs`.
Result of `cargo test --offline --test sverif`: all tests pass (fresh_points_f64,
fresh_points_f32, fresh_points_are_not_fixture_rows, error_variants_of_bad_inputs).
Stub check: `grep -rnE 'todo!|unimplemented!|panic!' src/` finds no stub.
Docs: `python3 -I tools/lint/check_fn_docs.py` prints `public function rustdoc sections: ok`.
Every function name of `spec/*.yaml` is a `pub fn` in `src/`.

## Findings

- F1 (grade B, SKIPPED statements): the statements marked SKIPPED below were not checked in this
  row. Reasons: (a) the 9 extension oracle generators (`gen_mode_matching.py`, `gen_round_trip.py`,
  `gen_m2_beam.py`, `gen_chromatic.py`, `gen_grin_power.py`, `gen_real_ray.py`,
  `gen_system_image.py`, `gen_system_seidel.py`, `gen_thin_lens_seidel.py`) are not driven by
  `fresh_points.py`; (b) the binding replay tests (capi, wasm, Go, cgo, Python) were not read
  function by function; (c) `cargo public-api` and `cargo llvm-cov` were unavailable, and the final Wine
  harness could not start (see Tools); (d) the properties of D4 were not given new tests. No statement is marked yes without a
  test or command that ran.

No finding of grade C, D or F was found, so there is no ignored test. No result differed from the
oracle on any fresh point (largest error is inside the route tolerances).
`cargo test --offline --test sverif -- --ignored` reports zero tests: there are no ignored tests.

## Tools that were missing or not run

- `cargo public-api`: SKIPPED, not installed. `cargo llvm-cov`: SKIPPED, not installed.
- mpmath installed is 1.3.0 (the fixtures name 1.4.1); the oracle formulas ran unchanged. No
  download was tried. `--upstream-src` was not used (`upstream none`); the `x` column holds the repository
  numpy route X values where available, with no additional upstream comparison.
- The local-cache gate passed through Rust, C, wasm, Go and Python checks on the first run,
  then the session find shim truncated the Perl file list. A rerun uses an exported shell
  function `find() { /usr/bin/find "$@"; }` so the unchanged gate receives complete filenames.
  Octave also needs a temporary directory outside the checkout: its packaging tests reject
  in-tree output. An exported `octave` function sets that process's `TMPDIR` accordingly;
  the gate otherwise retains the requested local temporary and cache folders.
- The rerun passed every stage through MATLAB tests and XLL compilation/lint. The final XLL
  harness could not start: `wineserver: mkdir <runtime>/wine/server-…: Read-only file system`
  (exit 1). Writable `TMPDIR` and `XDG_RUNTIME_DIR` overrides did not change Wine's selected
  runtime path. No gate check was disabled; `GATE GREEN` was not reached on this environment.

## Table of statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `tests/sverif.rs` calls every function of the matrix spec for f32 and f64 |
| D1.2 | yes | same, gaussian functions |
| D1.3 | yes | same, beam functions |
| D1.4 | yes | same, cavity functions |
| D1.5 | yes | same, lens functions |
| D1.6 | yes | same, cardinal_points |
| D1.7 | yes | same, surface_seidel |
| D1.8 | SKIPPED | functions exist in src; signatures not compared to the spec |
| D1.9 | SKIPPED | same |
| D1.10 | SKIPPED | same |
| D1.11 | SKIPPED | same |
| D1.12 | SKIPPED | same |
| D1.13 | SKIPPED | same |
| D1.14 | SKIPPED | same |
| D1.15 | SKIPPED | same |
| D1.16 | SKIPPED | same |
| D1.17 | yes | the 25 root imports compile in `tests/sverif.rs` |
| D1.18 | yes | f32 and f64 are used as `Float` in every replay |
| D1.19 | yes | `RayMatrix`, `Ray`, `Waist`, `Complex` built in `tests/sverif.rs` helpers |
| D1.20 | yes | `Error::InvalidInput {name,..}` and `Error::NoValue` matched in `fresh` |
| D1.21 | yes | stub grep finds nothing; every spec function name is a `pub fn` |
| D1.22 | SKIPPED | upstream coverage accounting not read |
| D1.23 | SKIPPED | PLAN crosswalk not read in this row |
| D2.1 | yes | fresh points, f64 and f32, matrix functions |
| D2.2 | yes | fresh points, gaussian functions |
| D2.3 | yes | fresh points, transform_q and waist_after_system |
| D2.4 | yes | fresh points, cavity functions |
| D2.5 | yes | fresh points, lens functions |
| D2.6 | yes | fresh points, cardinal_points |
| D2.7 | yes | fresh points, surface_seidel |
| D2.8 | SKIPPED | extension oracle not driven (F1a) |
| D2.9 | SKIPPED | same |
| D2.10 | SKIPPED | same |
| D2.11 | SKIPPED | same |
| D2.12 | SKIPPED | same |
| D2.13 | SKIPPED | same |
| D2.14 | SKIPPED | same |
| D2.15 | SKIPPED | same |
| D2.16 | SKIPPED | same |
| D2.17 | SKIPPED | unequal-index independent trace not written |
| D2.18 | SKIPPED | no upstream source path given |
| D2.19 | SKIPPED | dropped route X references not reviewed |
| D3.1 | yes | fresh points near the ends of the fixture inputs, matrix functions |
| D3.2 | yes | same, gaussian |
| D3.3 | yes | same, beam |
| D3.4 | yes | same, cavity, with both sides of g = 0 and g = 1 |
| D3.5 | yes | same, lens |
| D3.6 | yes | same, cardinal |
| D3.7 | yes | same, seidel |
| D3.8 | SKIPPED | F1a |
| D3.9 | SKIPPED | F1a |
| D3.10 | SKIPPED | F1a |
| D3.11 | SKIPPED | F1a |
| D3.12 | SKIPPED | F1a |
| D3.13 | SKIPPED | F1a |
| D3.14 | SKIPPED | F1a |
| D3.15 | SKIPPED | F1a |
| D3.16 | SKIPPED | F1a |
| D3.17 | SKIPPED | non-finite in every field not swept |
| D3.18 | SKIPPED | order of invalid arguments not swept |
| D3.19 | yes | both variants occur in the fresh rows and match (`fresh_points_f64`) |
| D3.20 | SKIPPED | f32 overflow cases not added |
| D3.21 | yes | near-flat g branches in the fresh cavity rows pass |
| D3.22 | yes | thin_lens_image on both sides of the focal distance passes |
| D3.23 | SKIPPED | not written |
| D3.24 | SKIPPED | matrix_power 0, 1, max u32 not run |
| D3.25 | SKIPPED | not written |
| D3.26 | SKIPPED | not written |
| D4.1 | SKIPPED | properties not re-run (fixture tests of the repo hold some) |
| D4.2 | SKIPPED | same |
| D4.3 | SKIPPED | same |
| D4.4 | SKIPPED | same |
| D4.5 | SKIPPED | same |
| D4.6 | SKIPPED | same |
| D4.7 | SKIPPED | same |
| D4.8 | SKIPPED | same |
| D4.9 | SKIPPED | same |
| D4.10 | SKIPPED | same |
| D4.11 | SKIPPED | same |
| D4.12 | SKIPPED | same |
| D4.13 | SKIPPED | same |
| D4.14 | SKIPPED | same |
| D4.15 | SKIPPED | same |
| D4.16 | SKIPPED | same |
| D4.17 | SKIPPED | same |
| D4.18 | SKIPPED | same |
| D4.19 | SKIPPED | same |
| D4.20 | SKIPPED | same |
| D4.21 | SKIPPED | same |
| D4.22 | SKIPPED | same |
| D4.23 | SKIPPED | same |
| D5.1 | SKIPPED | replay tests of the bindings not read (F1b) |
| D5.2 | SKIPPED | same |
| D5.3 | SKIPPED | same |
| D5.4 | SKIPPED | same |
| D5.5 | SKIPPED | same |
| D5.6 | SKIPPED | same |
| D5.7 | SKIPPED | same |
| D5.8 | SKIPPED | same |
| D5.9 | SKIPPED | same |
| D5.10 | SKIPPED | same |
| D5.11 | SKIPPED | same |
| D5.12 | SKIPPED | same |
| D6.1 | SKIPPED | doc text of each item not read |
| D6.2 | SKIPPED | same |
| D6.3 | SKIPPED | same |
| D6.4 | SKIPPED | same |
| D6.5 | SKIPPED | same |
| D6.6 | SKIPPED | same |
| D6.7 | SKIPPED | same |
| D7.1 | SKIPPED | provenance not re-read |
| D7.2 | SKIPPED | oracle independence not re-read |
| D7.3 | SKIPPED | tolerances of the other tests not compared |
| D7.4 | SKIPPED | test labels not audited |
| D7.5 | yes | `fresh_points_are_not_fixture_rows` passes; header names the script, date, mpmath |
| D7.6 | SKIPPED | host and microcontroller no_std builds pass; core constraint audit not repeated |
| D7.7 | SKIPPED | 117 unique DoD rows; gate ran, but Wine runtime directory is read-only (Tools) |

SVERIF: B 2026-12-06 3174dbc
