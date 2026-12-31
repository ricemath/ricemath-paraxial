Continue the C number forms implementation and resolve the retained Python export review failure.
Read repository rules and inspect the failing export check before changing its compatibility policy.
Preserve existing C signatures and generated fixtures; run focused tests through mw-test.
Leave the full project gate to merge tests as required by this run.
Located strict Python export comparison; defer only unbound numeric forms with an existing plain C export, preserving checks for all current Python prototypes. Focused pre-change test submitted through mw-test.
Updated Python export policy and formatted the touched test file; mw-test routes Python selections into cargo in this project and reports zero tests. Building native prerequisites and checking existing C boundary/example tests through mw-test.
C numeric boundary and generated example tests passed through mw-test (126 generated examples plus boundary checks). Ruff and formatting checks pass on the changed Python test; preparing its native replay prerequisites.
C clippy with -D warnings, rustfmt, lint-baseline validation, and both number-form generator checks passed. Python launch attempt identified a missing launcher plugin; retrying with that unrelated plugin disabled in the invocation.
The stock mw-test Python path also requires an unavailable skybuild plugin. Using mw-test Node support with a temporary build-directory adapter to run the affected pytest files with their real native library and generated replay inputs; no launcher configuration changed.
Affected Python tests passed through mw-test using its Node adapter: python/tests/test_part1.py and test_part2.py, 6367 passed in 8.72s; export failure resolved and plain replay bits/errors preserved. Full gate remains reserved for merge tests.
Complete: Python export coverage now defers only unbound numeric forms whose plain C export exists. Affected Python replay/export tests and C numeric tests pass; workspace Clippy -D warnings, rustfmt, Ruff, lint baseline, generator checks and diff checks pass. Full gate is left to merge tests as instructed.
