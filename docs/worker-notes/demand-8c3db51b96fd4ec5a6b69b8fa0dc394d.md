# Worker notes: PARAXIAL-PYPI-NAME-PYRMATH

- Plan: git mv python/pyrmparaxial/ to python/pyrmathparaxial/, then rename every tracked text file naming the old prefix (pyrm -> pyrmath, PYRM -> PYRMATH).
- Add gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Then run tools/gate.sh and check the last line is GATE GREEN.
- Owner rule: no xargs; edits done per file with Write/Edit or a single perl call per literal path where needed.
