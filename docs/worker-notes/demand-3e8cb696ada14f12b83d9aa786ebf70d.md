Implement system imaging and inverse cardinal matrices within the assigned file set.
Read the repository plan and mathematical conventions before writing tests.
Add failing Rust coverage first, generate independent reference data, then implement the formulas.
Run focused tests with both feature modes and the declared gate; record any limitation here.
Read conventions, shared validation, existing oracle pattern and gate; wrote replay/property tests first and confirmed the base fails to compile for the missing APIs and generated tables. Next generate independent reference data and implement the formulas.
Generated both precision tables using closed forms and independent 60-digit matrix products, including thick-lens vertex checks. Added both APIs and their spec; running focused default/no_std tests before the full gate.
Focused tests pass in both modes. The gate caught a Rust semicolon lint and generator annotation/style lints; fixed those without suppressions, retained the measured bounds, and am rerunning the gate.
Generator now passes ruff without exceptions; compacted documentation and replay plumbing to respect the row line limit while retaining numerical and property coverage. Full gate is in progress.
Full default-mode tests, doctests and validation report pass; gate is now running no_std coverage. Diff is limited to the six assigned files and required worker notes, with fewer than 400 added lines.
Finished: both focused feature modes pass; full gate ends GATE GREEN, including microcontroller build. Regenerated tables reproducibly, verified scope and whitespace, and left all code, tests, data and spec complete.
