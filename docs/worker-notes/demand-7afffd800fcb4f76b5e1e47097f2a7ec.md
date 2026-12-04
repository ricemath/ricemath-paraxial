I will add regression tests for missing gate prerequisites and workflow action pins.
I will make tools/gate.sh check all required tools and targets before builds.
I will remove optional tool/target skips while retaining repository-file guards.
I will run the focused Node tests and the declared project gate, and record results.
Added 45 failing Node regression tests first; updated gate prerequisite checks, workflow pin check, and mandatory language checks; validating shell syntax and focused tests.
Focused Node suite now passes all 45 tests; shell syntax passes. Started full gate; checking prerequisite availability and the existing Rust test conflict.
Confirmed existing Rust gate tests: 7 pass, 1 stale Node-skip assertion fails; tests/gate.rs remains untouched because scope approval is pending.
Full gate exits 1 as required for missing x86_64-pc-windows-gnu. Preserved no-C-files and no-JavaScript-files guards; excel/manifest.xml and excel/tools/addin.mjs guards do not exist in this gate.
Stopping with NEEDS_OWNER.json requesting permission to update the conflicting Rust test; all 45 new Node regression tests and bash syntax checks pass.
