Repair the round-trip oracle generator findings while preserving the planned numerical behavior.
Read the repository rules and inspect the current implementation before editing.
Reduce unnecessary helper functions, use existing oracle helpers where appropriate, and resolve dependency discovery without suppressions.
Run focused Rust tests, generator checks, and the project gate; record outcomes here.
The existing implementation and Rust replay tests are present. CodeGraph reports an empty current-checkout index, so inspection uses direct reads. The requested oracle interpreter is absent; dependency availability must be checked before regeneration.
