I will inspect the existing wasm number forms and the required C and documentation inputs.
I will implement missing generator, bindings, declarations, tests, and documentation within this task scope.
I will run focused wasm and shared coverage/lint checks, without running the whole gate.
Implemented generated metadata and Rust ratio dispatch; next compile and expand coverage from table examples.
Initial compile found inline-module path resolution; changed the new transport module to the existing include pattern. Generated suffix declarations and integration lists are written.
Focused regression failed against the original wasm because the ratio exports were absent. Compilation fixes are applied; expanding generated examples and coverage next.
Generated coverage now includes table examples and exact formula answers. Language coverage passes after removing obsolete wasm gaps; building wasm and running full workspace clippy plus focused replays.
The unchanged plain-function replay passes: 7306 fixture rows and 6234 named-member rows have equal bits. Correcting coverage test sample filtering and a domain-invalid signed-limit example.
All 59 number-form tests pass in 0.25 seconds; declaration parity and plain fixture replay pass. Splitting generated dispatch handlers to satisfy clippy without lint exceptions.
Excel replay passes all six tests, including wrapper coverage. All number forms and existing measured/mode checks pass; the duplicate documentation section has been merged into its original position.
Final lint cleanup removes the last long Python line; workspace clippy has passed with -D warnings. Whole-gate execution remains reserved for the factory under the session rule.
Finished: 59 generated-form tests, 50 Excel tests, wasm/C focused Rust tests, fixture bit replay, declarations, generator checks, rustfmt, workspace clippy, ruff and lint baseline checks pass. The dedicated wasm number-form gate step also passes; full gate is left to factory as instructed.
