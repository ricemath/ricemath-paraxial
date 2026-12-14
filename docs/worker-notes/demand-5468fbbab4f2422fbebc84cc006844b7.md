I will compare the gate prerequisites with the GitHub runner setup.
I will add regression checks before fixing missing setup steps.
I will keep changes within the workflow scope and leave the gate checks intact.
I will run focused checks and the project gate to verify the result.
The setup omits maturin and the separate pyo3 lockfile fetch. I will test these gaps and Python venv support before changing setup.
