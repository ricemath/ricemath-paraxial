Continue the existing C number forms implementation and resolve the retained Python export review.
Inspect repository rules and the Python export test, then replace its redundant set construction as requested.
Run focused checks through mw-test; leave the whole gate for merge tests per the session instruction.
Keep existing C behavior, generated fixtures, and task scope unchanged.
Replaced set(names) with names.copy() exactly as the retained FURB123 finding requested; focused export test submitted through mw-test, with file-level lint checks next.
Ruff checks and formatting pass for the changed test. mw-test defaults to Cargo here and rejected both Python selections; checking its runner interface before retrying the focused Python test. Refurb no longer reports FURB123; it reports an unrelated existing FURB173.
Configured mw-test to use Python with the repository package path and disable its unavailable SkyBuild-only plugin; the focused test file now runs against the existing native library and generated fixture replay data.
