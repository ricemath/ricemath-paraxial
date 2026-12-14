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
