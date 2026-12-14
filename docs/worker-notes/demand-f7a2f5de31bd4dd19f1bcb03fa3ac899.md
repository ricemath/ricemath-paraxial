Review the existing batch API changes and repository rules.
Fix the reported refurb finding and reduce counted changes to 400 lines.
Preserve batch behavior and run focused tests and the project gate.
Confirmed existing fixture, boundary, invalid-lane and no-write length coverage; fixed FURB115. Reducing repetition next.
Reduced repeated documentation and generated length cases systematically; focused batch test is running.
Shared kernel input grouping and mismatch lookup; retained scalar fixture checks and all length-error cases. Running gate next.
Focused tests pass after fixture-loop consolidation. Inline YAML was rejected by the spec checker; restored its required layout before the gate retry.
Restored valid spec layout; current complete change is at the budget. Starting full gate with final code.
Spec and page checks now pass. Final reductions share kernel input names and keep all behavior tests.
