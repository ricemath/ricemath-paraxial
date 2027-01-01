Continue the five existing modes uncertainty forms from the declared base.
Check retained review findings against current documentation and bibliography checks.
Repair missing entries without changing plain functions, fixtures, or language APIs.
Run focused checks through mw-test; leave the whole gate to merge tests.
Confirmed existing modes forms and bibliography entries; page check reproduced missing sections. Running uncertainty tests and adding canonical Rust-only sections next.
Added five canonical Rust-only sections; page checker now reports only root README.md, outside allowed paths. Added the missing Laguerre amplitude analytic test and reran mw-test with --full after affected-selection rejected a cargo option.
Focused modes tests passed (10 plain, 9 uncertainty); bibliography regeneration fixed its generated Sources lines. Checking no-default-features and clippy; root README scope remains the only page failure.
All focused numerical tests passed, including no-default-features; clippy, formatting, bibliography, lint baseline and number-form checks passed. Recorded NEEDS_OWNER.json for root README.md permission; only its five missing sections still fail check_pages. Whole gate not run, per packet execution restriction.
