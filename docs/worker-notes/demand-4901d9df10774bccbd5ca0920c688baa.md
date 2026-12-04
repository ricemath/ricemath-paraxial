Implement the seven requested C export pairs using existing export macros.
Write unit coverage first, then update generated declarations, replay, smoke tests and documentation.
Preserve core APIs and caller-owned error details; run focused tests and the project gate.
The current base already contains all seven export pairs and their replay/smoke coverage; checking completeness and gate failures before making narrow fixes.
Existing tests cover core bits, field codes and null outputs for both precisions. Next check full gate and add boundary tests for the slice wrapper.
Focused C API tests passed: 52 unit, 12 replay, 2 thread tests. Added boundary coverage for all system-Seidel input pointers, impossible slice lengths and empty systems.
Corrected export unit descriptions and documented Seidel slice limits. Existing signatures and core behavior match the packet; no function skipped.
New boundary tests pass in f64/f32. Gate reached WASM build; reverted an unnecessary size_of qualification rejected by target lint. Re-running gate against final source.
Final source passes formatting, clippy, lint baselines and generated-header checks. Full gate is running; no wrapper compatibility edits have been necessary.
Gate passed Rust workspace/no_std tests, C smoke (297 checks), generated header and WASM replay (6658 rows with equal bits); continuing remaining language checks.
Go lint reports zero issues despite read-only cache warnings. Gate is now running Go race tests and benchmarks; no source changes remain planned.
