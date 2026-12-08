# Worker notes: PARAXIAL-PYPI-NAME-PYRMATH

- Plan: git mv python/pyrmparaxial/ to python/pyrmathparaxial/, then rename every tracked text file naming the old prefix (pyrm -> pyrmath, PYRM -> PYRMATH).
- Add gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Then run tools/gate.sh and check the last line is GATE GREEN.
- Owner rule: no xargs; edits done per file with Write/Edit or a single perl call per literal path where needed.
- 2026-12-08T14:41:02Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .git-msg/pyrmath-rename.txt, .github/workflows/wheels.yml, README.md, docs/planning/milestone_PARAXIAL-MS-RELEASE-dc75e8f4.md, docs/python.md, docs/worker-notes/demand-8c3db51b96fd4ec5a6b69b8fa0dc394d.md, python/.gitignore, python/__init__.py, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/functions.rs.
- 2026-12-08T14:42:03Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .git-msg/pyrmath-rename.txt, .github/workflows/wheels.yml, README.md, docs/planning/milestone_PARAXIAL-MS-RELEASE-dc75e8f4.md, docs/python.md, docs/worker-notes/demand-8c3db51b96fd4ec5a6b69b8fa0dc394d.md, python/.gitignore, python/__init__.py, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/functions.rs.
