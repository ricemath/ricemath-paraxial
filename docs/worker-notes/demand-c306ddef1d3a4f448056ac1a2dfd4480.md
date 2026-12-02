Implement C input validation, null-pointer, and independent-thread checks in the two assigned test files.
Use existing fixture rows and Rust core results as references, including full error details.
Verify a swapped curved-interface argument mapping is detected, then restore it.
Run the focused tests and tools/gate.sh; record counts and timings here for the launcher commit.
Added table-driven nonfinite-field and null-pointer checks, including poisoned details and null optional details; first focused replay build is running.
Thread tests pass: f64 has 186 baseline rows and 2232 concurrent calls; f32 has 183 rows and 2196 calls (0.01 s combined). Fixed a reference-depth compile error in null-case iteration; replay rerun underway.
All individual input and null checks pass; corrected asserted totals to 196 nonfinite cases and 40 null cases per precision. Empty system slices have no fields, so the first nonempty fixture supplies the mutation seed; null length-zero remains explicit.
Swapping the curved-interface export argument names made both input tests fail at curved_interface argument=index_before field=0 bad=NaN; restored original immediately. Replay passes: 196 input cases and 40 null cases/type; suite 0.02 s. Addressed thread-test Clippy indexing diagnostics without lint exceptions.
First gate stopped at Clippy: replaced new unchecked slice indexing with checked reads and moved argument-code conversion into the table expansion. No library fix or fixture change was needed; full gate rerun is in progress.
Full gate passed fixture/spec/doc checks, formatting, Rust Clippy and lint baselines, plus C/Python/shell checks; workspace test compilation is still running. Final code adds 376 lines across the two assigned test files.
Workspace and no_std test suites pass. Gate timings: replay 0.03 s (6 tests, original replay counts retained), threads 0.01 s (2 tests). Documentation checks pass; microcontroller and C build checks are finishing.
COMPLETE: tools/gate.sh exited 0 with final line GATE GREEN. Across f64/f32: 392 nonfinite cases, 80 null cases (160 calls), 369 thread baselines and 4428 concurrent calls; swapped curved-interface mapping detected in both precisions. Production code restored, no fixture edits; launcher handles the commit.
