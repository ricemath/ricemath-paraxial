# Open-finding dispositions

The earlier task proposals are superseded by this audit. No new grade is assigned.
The per-spec evidence and limitations are in [repair-audit.md](repair-audit.md).

- F1: repaired where repository evidence exists: fresh extension points and D4
  properties run in `tests/sverif.rs`; its remaining subitems are listed below.
- F2 / D5.11: repaired by the existing `docs/excel-xll.md` rare-status text and
  `capi/tests/xll_status.c`. Other binding fixes remain documented in report.md;
  deferred binding surfaces are unavailable, not failed numerical functions.
- F3: repaired by the existing D3 boundary sweeps and D2.17 independent trace in
  `tests/sverif.rs`; the documented nonfinite Seidel-sums NoValue rule is retained.
- F4 / D1.23: cannot be repaired in this packet: the erroneous adjustment 2 and
  later list are in protected `PLAN.md`, outside allowed paths. The report's
  extension crosswalk remains the evidence of actual implemented scope.
- D2.19: repaired. `python3 -I tools/sverif/audit_x.py` reports
  `X omission audit: ok {'kept': 2357, 'dropped': 62, 'unavailable': 484}`.
  `d2_19_fresh_replay_rejects_an_x_outside_the_coarse_bound` failed before the
  guard and passes with it; `d2_19_missing_x_does_not_skip_route_o` proves O
  rejection remains active with X absent. No fixture values changed.
- D7.4: repaired for the 16 DOD specs: labels, O/X/P assertions and explicit
  packaged-source skip reasons are reviewed in repair-audit.md. No ignored Rust
  tests exist. The obsolete D5/D6 header in `tests/sverif.rs` was corrected.
- F5 / D7.3: replay-bound audit repaired; the full criterion cannot be certified
  from this repository. The audit names unsupported historical property budgets
  (including 1e-13, 1e-5, 128/256/4096 epsilon). No supplied derivation proves
  they were chosen before measuring crate errors; that history cannot be recreated.
- D7.2: incorrect import claim repaired in report.md. The GRIN generator's
  SciPy source lacks a provenance entry; it was not executed here. Authorized
  licence/source evidence is unavailable offline, so that part cannot be closed.
- D1.22 / upstream D2.18: cannot be closed here: no authorized upstream optics
  source copy is supplied. The numpy route and unavailable comparisons are
  distinguished in repair-audit.md; no source locator or result is invented.
- D7.7 and previously unrun public-api/llvm-cov checks: cannot be certified by
  this session. Whole-gate checks are reserved for merge tests; those tool outputs
  are absent. Earlier gate results in report.md are historical evidence only.

Focused proof: `cargo test --offline --locked -j 2 --test sverif` gives
40 passed, 0 failed, 0 ignored. The mw-test wrapper failed before test collection
by passing pytest options to cargo; direct focused Rust commands supply the proof.
The same 40 SVERIF tests also pass with `--no-default-features`. The 16
spec-module targets and `replay_guard` pass in the focused default-feature run.
