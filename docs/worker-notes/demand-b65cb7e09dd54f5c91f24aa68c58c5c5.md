# PARAXIAL-FN-DOCS-2
Will add Usage/Errors/Examples/See also rustdoc to 10 pub fns in src/matrix.rs, seidel.rs, types.rs; docs only.
Numbers come from spec/*.yaml and code. Verify with cargo test --doc, cargo doc, tools/gate.sh.
- read sources next
- docs written into the 3 files (types: only identity, the one non-const pub fn the count of 1 matches); next: doctests + gate
- gate GREEN, doc diff is comment-only; made seidel Usage list units/ranges; rerun gate, then done
