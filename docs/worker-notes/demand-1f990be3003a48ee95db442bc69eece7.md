Check the merged C number-form implementation against the work packet.
Preserve existing signatures and generated-fixture provenance.
Fix gaps in generators, coverage, and documentation within task scope.
Run focused checks through mw-test; whole gate is reserved for merge tests.
Initial check: native C f32 forms exist; ratio and integer forms need generation. CodeGraph has no indexed symbols, so direct source reads are required.
