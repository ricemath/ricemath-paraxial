I will compare the gate prerequisites with the GitHub runner setup.
I will add regression checks before fixing missing setup steps.
I will keep changes within the workflow scope and leave the gate checks intact.
I will run focused checks and the project gate to verify the result.
The setup omits maturin and the separate pyo3 lockfile fetch. I will test these gaps and Python venv support before changing setup.
The new coverage test failed on the old setup. Setup now installs maturin 1.16.0 and Python venv support, fetches pyo3 dependencies, and pins Node to 22.22.1 in both gate jobs. All 86 focused tests pass; the full gate is running.
Coverage now checks both workflows, names each removed prerequisite, and detects new required tools or Python modules. The gate has passed prerequisite tests and Rust clippy and is building the C bindings.
