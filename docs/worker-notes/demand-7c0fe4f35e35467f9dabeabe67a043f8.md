Plan: build php package via tools/gen_php.py (generator), tests, page, gate.sh. Mirror java/ pattern.
Surveyed headers: 300 fns; shapes: scalars, structs in/out, measured, slices values/std_dev/corr+out_grad. Next: write gen_php.py
- 2026-12-28T00:57:05Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-7c0fe4f35e35467f9dabeabe67a043f8.md.
Design done: Types.php/Paraxial.php/ParaxialUncertain.php generated + Native/Exception hand; page sections from functions.md. Writing gen_php.py now.
- 2026-12-28T00:59:07Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-7c0fe4f35e35467f9dabeabe67a043f8.md.
gen_php.py + Native etc written, generator runs; next: smoke test, tests, gate.sh, page
tests+gate.sh written, replay green; next: ruff on gen_php, README page text
page+gate green; final commit
