Implement the seven beam, cardinal and cavity C exports and their f32 twins.
Start with failing unit tests; preserve core result bits and caller-owned error details.
Extend fixture replay and C smoke coverage; regenerate the header and run the project gate.
CodeGraph has an empty index; direct reads confirm all seven signatures are unchanged and lack exports.
Existing scalar/struct export macros suffice; the tuple needs ordered, atomic caller-owned outputs.
Tests first failed solely on fourteen missing symbols. Exports now compile; corrected the overlap null-output position.
Generalized the existing tuple macro and extended header generation for five-input tuples; supplemental fixture replay is in progress.
Focused C API suite passes: 38 unit tests, eight replay tests and two thread tests; supplemental replay covers 253 fixture rows.
Generated the fourteen declarations and added C smoke checks and function documentation. Full gate is running.
Gate passed Rust lint; C lint required separate smoke helper functions and single-variable declarations. Fixed without exceptions.
C lint now passes without exceptions; workspace tests are compiling. Header generator also handles rustfmt multiline tuple invocations.
Gate blocker: wasm/src/lib.rs::the_name_table_has_the_c_export_lines expects 33 lines, now 39; wasm/ is explicitly forbidden. No protected file was edited.
Owner decision recorded in NEEDS_OWNER.json: recommend permission to update only that assertion, keeping the WebAssembly API unchanged.
Final verification: standalone C99 smoke passes (269 checks); generated header check passes. All seven exports and twins are implemented; full gate awaits the protected WebAssembly assertion decision.
