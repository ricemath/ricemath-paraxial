I will verify the five existing modes uncertainty forms and their acceptance tests.
I will resolve retained bibliography and function-page review findings in their owning files.
I will run focused checks with mw-test; the whole gate is reserved for merge tests.
I will preserve the plain functions, fixtures, and task plan.

Verified all five forms, analytic tests, and bibliography entries exist; checking the missing README sections before fixing them.

Added all five reference sections to README without removing existing text; page and bibliography checks now pass. mw-test rejects Rust paths as filters and --test with an unsupported --collect-only; investigating the focused invocation.

Focused mw-test --full tests/uncertain_modes.rs passed all 9 tests in 0.04 s. Regenerated Kotlin/PHP/Swift pages; page, bibliography and generator checks pass. Running relevant documentation and plain-result regressions next.

The approachable-docs regression found missing usage wording in the first paragraph of all five Rust forms; added a sentence explaining independent measurement uncertainty. Numeric-slope unit tests passed all 3 cases.

All six focused Rust test files passed, including plain API snapshots and documentation regressions; no_std uncertainty tests and clippy pass. Final checks cover the five measured-input documentation examples and generated-page consistency.
Final: all five measured-input doctests pass; the six focused Rust integration files, 3 slope tests, 9 no_std uncertainty tests, focused clippy, rustfmt, page/bibliography/generator/lint/spec/fixture checks pass. README and generated Kotlin/PHP/Swift page findings are resolved; Rust introductions now satisfy the existing approachable-docs test. The full gate was not run, as required by this packet; merge tests must run it. The base diff whitespace check reports only generator-produced empty final TSV columns, preserved as generated. No conflict additions needed relocation.
