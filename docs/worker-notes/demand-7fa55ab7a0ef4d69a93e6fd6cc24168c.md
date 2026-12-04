Continue the existing XLL implementation and resolve the retained lint review findings.
Read PLAN.md and AGENTS.md before inspecting the affected C files and gate configuration.
Remove the need for lint exceptions within the permitted XLL paths; preserve the planned API and tests.
Run focused lint checks and tools/gate.sh, recording results and any environment limits.
Reproduced all three unbaselined suppression failures; replaced late alias writes with registration initialization and separate invalid-input arrays. The focused lint-standard check and XLL cppcheck now pass without exceptions; next run the full gate.
The full gate passed lint-standard self-tests and the standard Rust test suite; it is now checking no_std and language bindings. Diff whitespace checks pass; only the two permitted C files and these required notes changed in this attempt.
