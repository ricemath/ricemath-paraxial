I will compare the gate prerequisites with the GitHub runner setup.
I will add regression checks before fixing missing setup steps.
I will keep changes within the workflow scope and leave the gate checks intact.
I will run focused checks and the project gate to verify the result.
The setup omits maturin and the separate pyo3 lockfile fetch. I will test these gaps and Python venv support before changing setup.
The new coverage test failed on the old setup. Setup now installs maturin 1.16.0 and Python venv support, fetches pyo3 dependencies, and pins Node to 22.22.1 in both gate jobs. All 86 focused tests pass; the full gate is running.
Coverage now checks both workflows, names each removed prerequisite, and detects new required tools or Python modules. The gate has passed prerequisite tests and Rust clippy and is building the C bindings.
All 92 focused tests pass. Language tool pins are Rust 1.100.1, Node 22.22.1, Go 1.26.11, TypeScript 5.9.3, ruff 0.17.6, pytest 9.2.0, maturin 1.16.0, miss_hit 0.9.44, gofumpt 0.8.0, goimports 0.31.0, staticcheck 0.8.2, and golangci-lint 2.15.0. System packages still use Ubuntu 24.04 package versions.
- 2026-12-14T19:15:04Z launcher: no commit for 60 s; 278 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-5468fbbab4f2422fbebc84cc006844b7.md.
The full gate has passed lint checks and the Rust test suites so far. It continues through the existing binding and platform checks; no gate step was changed or skipped.
Rust documentation, the microcontroller target, C fixture replay, and 51 C documentation examples passed. The gate is now checking WebAssembly.
WebAssembly replay matched all 6,658 fixture rows. Go lint and race tests passed. Go cross builds are running next.
The gate stopped at the standalone Go archive check: tar rejected git archive output. I am checking the command environment before changing the gate.
The command wrapper truncated the archive to 12 KB; /usr/bin/git produced a valid 1.3 MB archive with 68 entries. I restarted the unchanged gate with a shell function that uses /usr/bin/git only for the read-only archive command.
- 2026-12-14T19:20:07Z launcher: no commit for 60 s; 581 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-5468fbbab4f2422fbebc84cc006844b7.md.
The rerun passed all 92 prerequisite tests and repeated the earlier checks successfully. It has reached Go cross builds again.
The standalone Go check passed. Python passed 5,746 ctypes tests and 28 pyo3 tests. Ruff reported existing INP001 errors in python/tests/test_pypi_docs.py and test_readme.py; the existing gate continued after them. Python files remain outside scope. The wheel build is running.
The wheel built and all 7 installed-wheel tests passed. A second wrapper shortened null-separated find output, corrupting a Perl filename. I restarted the unchanged gate with system find and system git for archive only.
- 2026-12-14T19:23:09Z launcher: no commit for 60 s; 763 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-5468fbbab4f2422fbebc84cc006844b7.md.
The rerun with system archive and find commands passed standalone Go and reached Python again. The workflow changes and prerequisite tests remain unchanged.
Perl passed all 19,946 tests. MATLAB lint checks passed, and Octave tests are running. The remaining gate steps build and test the Windows XLL under Wine.
Octave replay and Windows cross build passed. Wine could not write its runtime directory under /run/user/1000. I restarted the unchanged gate with XDG_RUNTIME_DIR and disposable caches under target/.
The latest rerun passed the earlier checks and has reached Python again. Wine will use the writable runtime directory for the final XLL tests.
- 2026-12-14T19:27:40Z launcher: no commit for 60 s; 1034 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-5468fbbab4f2422fbebc84cc006844b7.md.
Python and Perl passed again. The gate is finishing Octave replay before the Wine checks.
Wine still tries to create its server directory under read-only /run/user/1000 despite XDG_RUNTIME_DIR. All prior gate steps completed. I am checking whether a fresh test prefix avoids the sandbox restriction.
Final: setup fixes and 92 regression tests are complete. Shell and Node syntax checks and diff checks pass. Full gate reached the Wine harness but cannot finish because Wine requires a server directory under read-only /run/user/1000, even with a fresh prefix. No GATE GREEN was obtained here. The XLL harness and status-decoder runtime tests need a writable runner. Existing Ruff INP001 diagnostics and distro-managed Ubuntu package versions remain as noted above. No gate step was weakened, and no library or fixture file was changed.
