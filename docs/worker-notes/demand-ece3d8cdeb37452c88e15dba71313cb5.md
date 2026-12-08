# Worker notes: PARAXIAL-README-FOR-RUST-USERS

Plan: rewrite README.md for crates.io users (intro, Install, Example, guides, tables, Other languages, Citations).
Remove publish-state and local-path text. Add tests/readme_for_users.rs. Update the heading list in
tests/doc_examples.rs (README contract test) to the new headings. Then run the focused tests and tools/gate.sh.
- Read README, doc_examples.rs and the status sections of the seven language documents.
- Python is partial (docs/python.md: seven core functions have no C export); the others are complete, not yet published.
- Wrote README and tests/readme_for_users.rs; updated the heading list in doc_examples.rs. Focused tests pass.
- Gate run 1 failed only on cargo fmt of the new test; applied the fmt diff by hand. Next: rerun gate.
- 2026-12-08T15:40:44Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-ece3d8cdeb37452c88e15dba71313cb5.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T15:41:45Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-ece3d8cdeb37452c88e15dba71313cb5.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T15:42:45Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-ece3d8cdeb37452c88e15dba71313cb5.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T15:43:45Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-ece3d8cdeb37452c88e15dba71313cb5.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- Gate run 2: exit 0, last line GATE GREEN. Done.
