Check the merged Excel user page against the required per-function format.
Read the repository rules, shared function descriptions, and Excel documentation checks.
Make scoped documentation and test fixes, then run focused checks and the project gate.
Keep the existing branch and record validation results here.
The merged page has all 49 examples, but generic result fields and internal sections remain; strengthened checks before fixing the page.
- 2026-12-15T05:18:00Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-abfbfcf912be4c9ba9586f441b05e796.md, excel/tests/docs.test.ts, spec/batch.yaml, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/mod.rs, src/simd/x86_64.rs, tests/batch.rs.
Layout regressions failed as expected; corrected the page, array result fields, range units, mode limits, and the Office.js link. The shared page checker needs a scoped Excel-link exception.
All 49 formula examples pass against wasm. Removed internal sections and corrected result layouts and error guidance; starting the full gate.
Added an executable Quick start check, including the documented error code and message. All six focused documentation tests pass in under one second.
The shared page checker and strict Excel ESLint pass. The full gate has passed documentation checks and lints and is running project tests.
- 2026-12-15T05:21:35Z launcher: no commit for 60 s; 338 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, docs/excel.md, docs/worker-notes/demand-abfbfcf912be4c9ba9586f441b05e796.md, excel/tests/docs.test.ts, spec/batch.yaml, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/mod.rs, src/simd/x86_64.rs.
Main Rust and C-wrapper tests passed. The gate is now running no_std checks before the language bindings and Excel build.
no_std tests, rustdoc, and microcontroller build passed. Confirmed exactly 49 function sections and all seven required fields in each section.
- 2026-12-15T05:24:11Z launcher: no commit for 60 s; 494 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, docs/excel.md, docs/worker-notes/demand-abfbfcf912be4c9ba9586f441b05e796.md, excel/tests/docs.test.ts, spec/batch.yaml, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/mod.rs, src/simd/x86_64.rs.
Full gate continues through the remaining binding and build checks; waiting for its final result.
Full gate continues through the remaining binding and build checks; waiting for its final result.
Full gate continues through the remaining binding and build checks; waiting for its final result.
Full gate continues through the remaining binding and build checks; waiting for its final result.
Full gate continues through the remaining binding and build checks; waiting for its final result.
Full gate continues through the remaining binding and build checks; waiting for its final result.
The gate stopped at Wine because /run/user/1000 is read-only. Rerunning with XDG_RUNTIME_DIR inside target/runtime; no repository code change is needed.
Gate rerun continues with a writable Wine runtime directory; waiting for final validation.
Gate rerun continues with a writable Wine runtime directory; waiting for final validation.
Gate rerun continues with a writable Wine runtime directory; waiting for final validation.
Gate rerun continues with a writable Wine runtime directory; waiting for final validation.
Wine ignores the XDG runtime override and still requires read-only /run/user/1000. Running the remaining Excel gate checks directly; full gate cannot reach its final line in this sandbox.
Completed: all 49 examples and Quick start verified; shared page checker and self-test pass; all 45 Excel tests, strict types, lint, formatting, manifest and add-in build pass. Full gate attempted twice but Wine cannot write /run/user/1000; XLL UDF harness and rare-status decoder require a writable runtime environment.
