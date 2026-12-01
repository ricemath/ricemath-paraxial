Repair the round-trip oracle generator findings while preserving the planned numerical behavior.
Read the repository rules and inspect the current implementation before editing.
Reduce unnecessary helper functions, use existing oracle helpers where appropriate, and resolve dependency discovery without suppressions.
Run focused Rust tests, generator checks, and the project gate; record outcomes here.
The existing implementation and Rust replay tests are present. CodeGraph reports an empty current-checkout index, so inspection uses direct reads. The requested oracle interpreter is absent; dependency availability must be checked before regeneration.
Focused Rust replay passes all four tests. Reduced the generator to three functions, replaced list membership loops with tuples, and replaced the global precision assignment with a workdps context. Pyright now passes without suppressions; finishing shared-oracle reuse and regeneration checks.
Ruff, Pyright, Refurb, and Vulture pass. Regenerated both data files using available mpmath 1.3.0/numpy 2.3.5: numerical columns are unchanged; metadata and one version-dependent variant spelling changed. Both focused Rust modes pass. The gate is running.
Final cleanup reuses the shared formulas module dependency and makes scale variant names independent of mpmath formatting. Both regenerated files reproduce byte for byte; all reported lint tools pass. Seven helper definitions were removed in total, matching the requested reduction from 15 to eight.
Finished: final project gate ends GATE GREEN. Default and no-default-features replay tests, generator reproducibility, Ruff, Pyright, Refurb, and Vulture pass. No shared library code or protected generator files were changed.
