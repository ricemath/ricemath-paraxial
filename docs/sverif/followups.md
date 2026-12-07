KEY_TAIL: SVERIF-FIX-R2-1-SKIPPED-CHECKS
TITLE: Paraxial SVERIF fix R2-1: tests for the statements still SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D2.17, D3.17, D3.18, D3.20, D3.23-D3.26). No ignored test is open; add new tests for the statements that had none. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a non-finite value in each input field of each function, when the test runs, then the function returns InvalidInput naming that field.
2. Given inputs that overflow in f32 but not in f64, when the test runs, then the result is an error or a value that agrees with the oracle.
3. Given matrix_power with exponent 0, 1 and u32::MAX, when the test runs, then the result is the identity, the matrix and a finite or error result.
4. Given the report, when it is read, then each of these statements is yes with the test name, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R2-2-DOC-GAPS
TITLE: Paraxial SVERIF fix R2-2: close the documentation findings D6.1, D6.2, D6.3, D6.7
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D6.1, D6.2, D6.3, D6.7). State the units of matrix_power and abbe_number, make the grin_medium and matrix_power examples compile, state the evaluation precision per item, and update the function count in PLAN.md and src/lib.rs from 25 to 49. Files it may change: src/matrix.rs, src/lens.rs, src/lib.rs, PLAN.md, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the docs of matrix_power and abbe_number, when they are read, then they state the units of every input and output.
2. Given the examples of grin_medium and matrix_power, when `cargo test --doc` runs, then they compile and pass.
3. Given src/lib.rs and PLAN.md, when they are read, then they state 49 functions.
4. Given the report, when it is read, then D6.1, D6.2, D6.3 and D6.7 are yes with evidence.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-FAILURE-ROWS
TITLE: Paraxial SVERIF fix R2-3: replay rows for the PANIC, UNKNOWN_ERROR and NULL_POINTER statuses
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5 gaps). Add replay checks for the status variants that have none in C, Python, Perl and MATLAB. Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, python/tests/test_replay.py, perl/t/10-replay.t, matlab/tests/test_replay.m, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a null pointer for each base argument, when the C replay runs, then the status is NULL_POINTER.
2. Given each binding test, when it decodes the PANIC and UNKNOWN_ERROR codes, then the error variant matches the C header.
3. Given the report, when it is read, then each D5 statement is yes or lists the remaining gap.
