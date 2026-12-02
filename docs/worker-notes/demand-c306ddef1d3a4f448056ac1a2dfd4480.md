Implement C input validation, null-pointer, and independent-thread checks in the two assigned test files.
Use existing fixture rows and Rust core results as references, including full error details.
Verify a swapped curved-interface argument mapping is detected, then restore it.
Run the focused tests and tools/gate.sh; record counts and timings here for the launcher commit.
Added table-driven nonfinite-field and null-pointer checks, including poisoned details and null optional details; first focused replay build is running.
Thread tests pass: f64 has 186 baseline rows and 2232 concurrent calls; f32 has 183 rows and 2196 calls (0.01 s combined). Fixed a reference-depth compile error in null-case iteration; replay rerun underway.
All individual input and null checks pass; corrected asserted totals to 196 nonfinite cases and 40 null cases per precision. Empty system slices have no fields, so the first nonempty fixture supplies the mutation seed; null length-zero remains explicit.
