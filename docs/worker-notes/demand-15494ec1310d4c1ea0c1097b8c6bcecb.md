Continue the existing implementation and resolve the retained bibliography findings.
Read the repository plan and rules, then inspect the five uncertainty forms and their tests.
Add missing documentation registrations through the writer parts, preserving existing formulas and public results.
Run focused checks with mw-test; the session forbids running the whole gate.
Reproduced all five missing bibliography entries with the focused checker; added same-as registrations in the task's own writer part. Existing forms and analytic tests are present.
Bibliography and lint-baseline checks pass. Initial mw-test invocations incorrectly selected unrelated Python tests and failed before Rust execution; trying the repository-documented explicit-file --full syntax.
The explicit single-target invocation mw-test --full tests/uncertain_modes.rs passes all 7 tests, including analytic spreads, plain-value bits, f32 values, errors and boundary warnings. Bibliography check and lint baseline pass; finishing plain-mode regression and focused lint checks.
Completed the five same-as bibliography registrations. Final checks pass: bibliography checker, 7 uncertainty-mode tests, 10 plain-mode tests, focused Clippy with warnings denied, rustfmt, lint-baseline checker and git diff --check. No source, fixture, or plain-result changes were needed; the whole gate was not run because this session reserves it for merge tests.
