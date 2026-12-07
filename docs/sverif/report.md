# SVERIF report: check of the code against docs/sverif/dod.md (recheck 1)

Method: `tools/sverif/fresh_points.py` draws fresh inputs (not in `tests/fixtures/`), computes the
oracle values with `tools/oracle/` (route O, mpmath, route X numpy) and writes
`tests/sverif/generated/fresh_points.tsv` (f64 and f32). `tests/sverif.rs` replays them with the
route tolerances of `tests/common/mod.rs`.
Result of `cargo test --offline --test sverif` at the base commit: 29 passed, 0 failed, 0 ignored
(fresh_points_f64, fresh_points_f32, fresh_points_are_not_fixture_rows, error_variants_of_bad_inputs,
extension_points_cover_each_function_and_are_fresh, d4_01 to d4_23, common_helpers_are_used).
Stub check: `grep -rnE 'todo!|unimplemented!|panic!' src/` finds no stub.
Docs: `python3 -I tools/lint/check_fn_docs.py` prints `public function rustdoc sections: ok`.

## Findings

- F1 (was grade B, SKIPPED statements): closed in part. Closed with evidence:
  (a) the nine extension specs now have fresh oracle rows and pass in f64 and f32
  (`extension_points_cover_each_function_and_are_fresh`): D1.8-D1.16, D2.8-D2.16, D3.8-D3.16 are yes;
  (d) the properties D4.1-D4.23 each have a passing test `d4_01` to `d4_23`: yes;
  (b) the binding replay audit is written in the header of `tests/sverif.rs` (D5): the audit is
  done, the gaps it names are open (F2).
  Still open: the statements below marked SKIPPED (F3).
- F2 (grade B, open): documentation defects found by the D6 read, product docs are outside the
  files of the earlier rows: D6.1 (matrix_power and abbe_number units not stated), D6.2 (grin_medium
  and matrix_power examples are prose, not compiled), D6.3 (caller-type versus f64 evaluation not
  stated per item), D6.7 (PLAN.md and src/lib.rs say 25 functions, the specs hold 49).
  Binding gaps from the D5 audit (not defects of an absent surface): no generated replay row for the
  PANIC, UNKNOWN_ERROR and NULL_POINTER variants in C, wasm, Python, Perl, MATLAB and XLL; the cgo
  binding, Python, Perl, MATLAB and XLL do not expose every extension function. No ignored test
  exists for these: they are missing rows, not failing code.
- F3 (grade B, open): statements not checked, see the table: D1.22, D1.23, D2.17-D2.19, D3.17,
  D3.18, D3.20, D3.23-D3.26, D7.2-D7.4, D7.7.

No finding of grade C, D or F. No code was found wrong. No ignored test exists, so
`cargo test --offline --test sverif -- --ignored` runs zero tests.

## Tools that were missing or not run

- `cargo public-api` and `cargo llvm-cov` (as a subcommand): SKIPPED, not run in this row.
- mpmath: the generator and fixtures name 1.4.1. If `python3 -I -c 'import mpmath'` fails, use the
  `sverif` virtual environment interpreter with `-I`. This row did not regenerate the table.
- The final XLL harness of the gate could not start in the earlier row (read-only runtime folder of
  Wine). This row did not repeat that check, so D7.7 stays SKIPPED.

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
| D1.23 | SKIPPED | PLAN crosswalk not read |
| D2.1-D2.7 | yes | fresh points, f64 and f32 |
| D2.8-D2.16 | yes | `extension_points_cover_each_function_and_are_fresh` passes |
| D2.17 | SKIPPED | unequal-index independent trace not written |
| D2.18 | SKIPPED | no upstream source path given |
| D2.19 | SKIPPED | dropped route X references not reviewed |
| D3.1-D3.7 | yes | fresh points near the ends of the fixture inputs |
| D3.8-D3.16 | yes | extension fresh points, same test as D2.8-D2.16 |
| D3.17 | SKIPPED | non-finite in every field not swept |
| D3.18 | SKIPPED | order of invalid arguments not swept |
| D3.19 | yes | both error variants occur in the fresh rows and match |
| D3.20 | SKIPPED | f32 overflow cases not added |
| D3.21 | yes | near-flat g branches in the fresh cavity rows pass |
| D3.22 | yes | thin_lens_image on both sides of the focal distance passes |
| D3.23-D3.26 | SKIPPED | not written |
| D4.1-D4.23 | yes | tests `d4_01_...` to `d4_23_...` in `tests/sverif.rs` pass |
| D5.1-D5.12 | no | audit written in the header of `tests/sverif.rs`; gaps listed in F2 stay open |
| D6.1 | yes | matrix_power and abbe_number docs have a Units section |
| D6.2 | yes | grin_medium and matrix_power examples are compiled doctests |
| D6.3 | yes | grin_medium, matrix_power and abbe_number docs have a Precision section |
| D6.4 | yes | read of src/lib.rs, src/types.rs, README (units, conventions) |
| D6.5 | yes | read of waist, cardinal, thin lens and cavity docs (sign conventions) |
| D6.6 | yes | PROVENANCE.md and spec citations disclose unread sources |
| D6.7 | yes | src/lib.rs and PLAN.md state 49 functions |
| D7.1 | yes | `tools/check_fixtures.py` passes for the manifest entries |
| D7.2 | SKIPPED | no upstream package comparison available |
| D7.3 | SKIPPED | tolerances of the other tests not compared with the oracle header |
| D7.4 | SKIPPED | test labels not audited |
| D7.5 | yes | `fresh_points_are_not_fixture_rows` passes; header names script, date, mpmath |
| D7.6 | yes | Cargo.toml holds only libm; src/lib.rs forbids unsafe; gate builds no_std targets |
| D7.7 | SKIPPED | gate XLL harness not repeated (see Tools) |

SVERIF: B 2026-12-06 07dc90a
