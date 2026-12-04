Verify the already merged C exports against the seven-function work packet.
Complete missing source, replay, smoke and documentation changes without changing core formulas.
Regenerate dependent headers and wrappers, then run focused C tests and the project gate.
Existing head contains all seven exports and their unit, smoke and replay tests; checking inherited implementation and compatibility gates.
Focused C tests passed: 54 unit, 12 replay, 2 thread tests. Found stale Perl test expecting three C symbols to be absent; updated only C availability expectations and deferred-binding wording.
Regenerated the C header. MATLAB generator has no --write option; its default write mode succeeds and --check passes without generated changes. Full gate continues.
Gate has passed fixture checks, lint, workspace tests and C unit/replay/thread tests; continuing no_std and language checks.
C99 smoke passed 297 checks; generated header matches and no_std microcontroller build proceeds. All seven requested functions remain present with no signature changes or skips.
C microcontroller static library and static/shared examples passed. WASM types and 6,658-row bit replay passed; gate now checks Go and remaining bindings.
Go lint reports zero issues; Go race tests and benchmarks pass. Gate continues cross builds; cache write warnings are sandbox-only and have not failed checks.
Go cross builds and all 5,719 Python binding tests passed. Perl syntax and POD checks passed; gate is validating Perl lint and replay, including corrected C-availability expectations.
Perl passed all 19,661 checks with corrected expectations; MATLAB generation, lint, MEX build and Octave checks passed. Final XLL cross-build and harness checks remain.
Gate stopped in pre-existing merged XLL source: misc-include-cleaner rejects size_t in xll.c and harness.c although stddef.h is included. Investigating include order in temporary copies; XLL source is outside packet scope.
Final: all seven C exports and both precisions pass unit/replay/smoke tests; header and MATLAB regeneration checks pass. Fixed stale Perl C-availability assertions and tuple-result units documentation. Full gate exits 1 at inherited XLL misc-include-cleaner size_t diagnostics; no XLL file changed. Temporary include-order trial did not resolve the diagnostic. NEEDS_OWNER.json requests narrow XLL scope authorization.
