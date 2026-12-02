Fix attempt: inspect the existing system image generator and repository rules.
Resolve reported Python typing and simplification findings within the assigned file set.
Reduce the function count to the stated budget and verify focused Rust tests and gate.
Generator now shares the oracle import and propagation elements; removed nested product helper to meet the eight-function budget. Initial lint caught private helper access; switched to public propagation_o and reran checks.
Both focused Rust modes passed. Generator validation exposed an incorrect mpmath matrix constructor call in the refactor; corrected it to explicit rows before regenerating and rerunning lint checks.
Generator completed successfully at 60 digits; pyright, refurb, vulture and ruff are clean. Full repository gate is running; checking final output next.
Complete: all reported findings resolved, generator rerun succeeded, focused tests passed in both feature modes, and tools/gate.sh ended GATE GREEN including the microcontroller build.
