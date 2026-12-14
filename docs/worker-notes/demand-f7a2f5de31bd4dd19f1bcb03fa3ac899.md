Read the plan and repository rules before choosing arithmetic batch candidates.
Write failing batch tests, then add bounded scalar kernels and length validation.
Keep scalar lane results bit-identical and preserve no_std without allocation.
Update required specifications and user pages, then run focused tests and the gate.
The new tests failed on missing exports before implementation. Selected Rayleigh range and divergence for fixed arithmetic beam sweeps; added scalar chunk execution and transactional shape checks.
Focused batch tests pass in 0.13 seconds. The spec checker now recognizes the batch module and reuses scalar oracle rows; next update user pages and report generation.
Updated user pages and added canonical Rust-only availability, with page-checker regression cases. This avoids touching the unassigned XLL page. Report generation now replays batch lanes against the unchanged scalar oracle rows. Started the full gate.
