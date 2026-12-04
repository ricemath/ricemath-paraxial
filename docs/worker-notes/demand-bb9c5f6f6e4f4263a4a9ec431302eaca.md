Review the merged C export implementation and reduce its change size below the 400-line budget.
Preserve all seven exports, both precisions, error coverage, and dependent wrapper compatibility.
Run the focused C API tests and the declared project gate after the reduction.
All seven exports are present; reducing duplicated Seidel wrappers while preserving coverage and generated signatures.
Shared the Seidel wrapper bodies without changing signatures or the header generator; focused C API tests now run.
Reused the common export-case test for matrix_power; all 68 focused C API tests still pass. Full gate is running.
Reduced the full task diff to 396 net lines including these notes. Gate passed C, Rust, WASM, Python, Perl and MATLAB checks, then failed on inherited XLL size_t include-cleaner errors outside scope; existing NEEDS_OWNER.json describes the required authorization.
Final: reduced code diff from 432 to 390 net lines, retaining all exports and tests; focused tests, final clippy, header checks and Perl tests pass. Full gate remains blocked only by inherited XLL lint; no out-of-scope XLL edit made.
