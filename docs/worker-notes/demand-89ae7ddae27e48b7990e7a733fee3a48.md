Implement the exact-number scanner and its in-memory self-test before adding the gate step.
Read the repository rules and inspect existing Python lint conventions.
Select only passing hand-written Rust sources; leave library arithmetic unchanged.
Run the focused self-test, scope check, lint, and gate-step checks; the factory runs the full gate.
- 2027-01-01T05:30:21Z launcher: no commit for 64 s; 127 s elapsed. Files changed so far: docs/worker-notes/demand-89ae7ddae27e48b7990e7a733fee3a48.md, tools/check_exact_numbers.py.
The initial rounded-third test failed before implementation; implemented lexical masking, rational checks and the required in-memory cases, then started focused verification.
Focused self-tests pass and initial lint findings were corrected. The scan matches the expected 28 passing files and four refused literals across matrix, matrix_u and uncertain; added the scope, gate fragment, documentation and two rule lines.
The standalone gate fragment prints its exact step and both success messages. Command-line regressions verify rounded-third rejection with file/line/literal, fraction acceptance, and missing-file rejection in 0.638 seconds using in-memory file reads; no Rust source was edited.
Ruff formatting is clean. Added regressions for integer suffixes, range endpoints and multiline tuple indices. An AGENTS append assertion using captured git-show text encountered the environment's shortened output; git diff confirms exactly two appended lines and no deletions, so verification now uses that bounded diff.
Final focused checks pass: all in-memory cases, the 28-file scope, CLI error/success paths, Ruff lint and format, shell syntax, the executed gate fragment, and scope/change contracts. Only the six task files plus this required notes file changed. Implementation is complete; the full gate remains for the factory as explicitly instructed.
