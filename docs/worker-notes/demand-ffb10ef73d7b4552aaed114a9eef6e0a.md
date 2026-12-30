Plan: add tools/gate_scope.py (from packet text), add review-scope block to tools/gate.sh after cd line, add tests/gate_scope.rs self-test wrapper, changelog line. Remove blank line in perl if temp commit exists. Run only self-test and sh -n.
- turn: reverting temp perl blank line to base text; bash -n gate.sh passes (sh -n fails only because script is bash)
- turn: committing perl revert; 18:07 57 steps left out for perl
- final: focused cargo test gate_scope passed (1 passed); self-test ok; bash -n ok; gate not run here (review runs it). Done.
