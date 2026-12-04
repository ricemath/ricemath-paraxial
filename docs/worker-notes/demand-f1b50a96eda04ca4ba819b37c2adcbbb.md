Inspect the retained Python replay implementation and reproduce the XLL gate failure.
Preserve fixture parity, existing task scope, and the authorized branch.
Run focused checks and the declared gate; record counts and timing for the launcher.
The retained replay tests are present. The launcher merged expanded XLL registrations; reproduce the full gate before selecting a fix.
CodeGraph reports an empty checkout index, so direct repository reads are used. The full gate has passed initial Rust and C checks; verify Python parity while it continues.
Ruff check and format checks pass. Rust workspace tests pass, including the wasm C-status regressions; focused Python replay is waiting for the shared Cargo build lock.
