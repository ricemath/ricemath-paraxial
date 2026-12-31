Fix the reported optional-type errors in the C number-form generator.
Preserve generated API behavior and existing task scope.
Run focused generator, typing, and C number-form checks through mw-test.
Reproduced all eight Pyright errors; added explicit declaration and parsed-number checks, preserving valid generated output.
Focused C boundary, generated-example, and fixture-replay tests pass through mw-test --full (5 seconds); Pyright and generator drift checks pass.
Ruff, Rust formatting, and lint baseline checks pass; workspace Clippy is running. Whole gate remains reserved for merge tests.
Finished: all eight reported Pyright errors fixed; generated outputs unchanged. Focused C tests, Pyright, Ruff, cargo fmt, workspace Clippy -D warnings, and lint baseline/self-test pass. Full gate is reserved for merge tests and was not run.
