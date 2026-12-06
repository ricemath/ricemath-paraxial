KEY_TAIL: SVERIF-FIX-1-EXTENSION-POINTS
TITLE: Paraxial SVERIF fix 1: fresh oracle points and properties for the nine extension specs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D1.8-D1.16, D2.8-D2.16, D3.8-D3.16, D4.1-D4.23). Extend tools/sverif/fresh_points.py to the oracle generators of the extension specs and add tests to tests/sverif.rs. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the extension oracle generators, when fresh_points.py runs, then tests/sverif/generated/fresh_points.tsv holds 3 to 6 fresh rows per extension function, none in tests/data.
2. Given those rows, when `cargo test --offline --test sverif` runs, then f64 and f32 values agree with the oracle inside the route tolerances.
3. Given the D4 properties, when the same command runs, then each property has a test that passes.

KEY_TAIL: SVERIF-FIX-2-BINDING-COVERAGE
TITLE: Paraxial SVERIF fix 2: audit the replay tests of the bindings and the doc statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D5.1-D5.12, D6.1-D6.7, D7.1-D7.4, D7.6). Read each replay test of the binding surfaces present on the base, name each function or error variant it does not cover, and add the missing replay rows in the allowed files. Files it may change: tests/sverif.rs, capi/tests/replay.rs, capi/tests/smoke.c. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding replay test, when it is read, then the report names every function and error variant it does not cover, or states none.
2. Given a function missing from a replay test, when the replay runs, then the added rows pass.
3. Given the public docs, when check_fn_docs.py and a read of each item run, then each D6 statement is marked yes or no with evidence.
