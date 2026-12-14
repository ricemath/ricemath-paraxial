Review the existing batch API changes and repository rules.
Fix the reported refurb finding and reduce counted changes to 400 lines.
Preserve batch behavior and run focused tests and the project gate.
Confirmed existing fixture, boundary, invalid-lane and no-write length coverage; fixed FURB115. Reducing repetition next.
Reduced repeated documentation and generated length cases systematically; focused batch test is running.
Shared kernel input grouping and mismatch lookup; retained scalar fixture checks and all length-error cases. Running gate next.
Focused tests pass after fixture-loop consolidation. Inline YAML was rejected by the spec checker; restored its required layout before the gate retry.
Restored valid spec layout; current complete change is at the budget. Starting full gate with final code.
Spec and page checks now pass. Final reductions share kernel input names and keep all behavior tests.
Final gate has passed prerequisites, fixture integrity and page checks; waiting for compiled and binding checks.
Gate caught forbidden indexing in the compact kernel; replaced it with iterators and retained bounded stack scratch.
Clippy and all lint checks pass; full gate is running Rust and binding tests.
- 2026-12-14T22:00:30Z launcher: no commit for 61 s; 432 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
Default and no_std Rust suites, doctests, validation report and microcontroller build pass; gate continues through bindings.
C release replay, smoke tests and 51 documentation examples pass; WebAssembly validation is running.
- 2026-12-14T22:03:36Z launcher: no commit for 61 s; 618 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
WebAssembly, Go and Python suites pass; wheel build succeeded and remaining binding checks continue.
Wheel installation and replay pass; Perl suites are progressing without test failures.
- 2026-12-14T22:06:13Z launcher: no commit for 62 s; 775 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
Perl and MATLAB/Octave checks pass. XLL build and final Excel checks are running.
Gate reached Wine but /run/user/1000 is read-only. Retrying with a writable XDG_RUNTIME_DIR under target/.
- 2026-12-14T22:08:50Z launcher: no commit for 62 s; 932 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
Gate retry with writable runtime passed Rust, no_std and C checks again; no code changes were needed for the Wine environment.
- 2026-12-14T22:10:24Z launcher: no commit for 61 s; 1026 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
Runtime-directory retry passed WebAssembly, Go and Python again; wheel build succeeded.
- 2026-12-14T22:11:57Z launcher: no commit for 61 s; 1119 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
Perl and Octave passed on the retry; gate is at the XLL cross-build and runtime checks.
- 2026-12-14T22:14:02Z launcher: no commit for 61 s; 1244 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-f7a2f5de31bd4dd19f1bcb03fa3ac899.md, examples/validation_report.rs, go/README.md, python/README.md.
Wine still targets /run/user/1000 despite XDG override; private mount namespaces are blocked. Running the remaining Excel gate steps separately.
Finished: FURB115 fixed; batch Rust code and tests total 249 lines. All runnable checks pass, including separate Excel continuation; its GATE GREEN is not a full-gate success. Full gate remains blocked only by Wine runtime permissions; factory must run excel-xll/tests/harness.c and capi/tests/xll_status.c. Candidate selection rationale remains in docs/benchmarks.md.
