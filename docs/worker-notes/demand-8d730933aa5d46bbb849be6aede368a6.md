# Worker notes demand-8d730933
- Plan: add docs/pages/examples.md (3-6 worked examples, Rust+Python blocks, printed results).
- Check them with the page checker that exists (tools/document_examples.py or tests/doc_examples.rs).
- Add one README line after ## Install, and a CHANGELOG.d or CHANGELOG.md line.
- Run only the focused tests and fmt/clippy, not the whole gate.
- Decided: each Rust block returns Ok(report); tests/worked_examples.rs runs them and compares to the page's text result block (CARGO_MANIFEST_DIR, skip when docs/pages absent).
- Page has no user-page marker, so check_pages/check_basics skip it. Python blocks cannot run here (no built module): will say so.
- page results from code run: ex2 radius 0.604 mm (hand estimate was wrong, code decides). Next: run tests, README, CHANGELOG.d, commit.
- tests/worked_examples.rs passes (2 tests), fmt ok, clippy ok. Running README tests next, then commit.
- Last: links test failed on missing docs/pages/bibliography.md; ran tools/bibliography.py --write; doc_examples 15 pass. Committing now.
