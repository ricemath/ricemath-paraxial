KEY_TAIL: SVERIF-FIX-R4-1-XLL-AND-PLAN-DOC-TEXT
TITLE: Paraxial SVERIF fix R4-1: XLL rare-status cell error and PLAN later list (F2 D5.11, F4 D1.23)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 (D5.11, documentation item) and F4 (D1.23). No ignored test is open. State in docs/excel-xll.md that NULL_POINTER, PANIC and UNKNOWN_ERROR give #VALUE!, as `capi/tests/xll_status.c` checks. Update the PLAN.md adjustment 2 and the "Later, not in 0.1" list so that the nine present extensions are not called later; keep the remaining exclusions and their reasons. Files it may change: docs/excel-xll.md, PLAN.md, docs/sverif/report.md. Limits: documents only, no code change. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/excel-xll.md, when it is read, then it names #VALUE! as the cell error of NULL_POINTER, PANIC and UNKNOWN_ERROR.
2. Given PLAN.md, when its later list is read, then real ray tracing, M^2 and higher-order mode phases, chromatic aberration, system and thin-lens Seidel and round-trip analysis are not called later.
3. Given PLAN.md, when it is read, then ring cavities, astigmatic and elliptical beams, glass dispersion and unit types stay excluded with their reasons.
4. Given docs/sverif/report.md, when it is read, then D5.11 is yes and F4 is closed with evidence.

KEY_TAIL: SVERIF-FIX-R4-2-TOLERANCE-LABEL-AUDIT
TITLE: Paraxial SVERIF fix R4-2: tolerance, label and X-omission audit (D2.19, D7.3, D7.4)
SIZE: m
DEPENDS_ON: none
TEXT: Statements D2.19, D7.3 and D7.4 stay SKIPPED. Audit the X omission threshold of tools/oracle/, the tolerance of each assertion of the test files against the spec and oracle header bounds, and the test labels against their assertions; add a test where an assertion is missing. If an assertion is wider than its bound, record a finding and do not change code. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the oracle generators, when the X omissions are read, then each omitted X value follows the documented coarse threshold, and route O still checks the row.
2. Given each test assertion, when its bound is compared with the spec and oracle header, then no bound is wider, or a finding names it.
3. Given each test label, when its body is read, then it checks the named behavior, and every ignore or skip has a reason.
4. Given docs/sverif/report.md, when it is read, then D2.19, D7.3 and D7.4 are yes, or a finding with evidence names the defect.

STATUS OF FINDINGS (this row):
- F2 (D5.11): repaired. `docs/excel-xll.md` names #VALUE! for NULL_POINTER, PANIC and UNKNOWN_ERROR; `capi/tests/xll_status.c` is the check.
- F4 (D1.23): not repaired here. PLAN.md (repository root) is outside the allowed paths of this row, so its adjustment 2 and "Later, not in 0.1" list are unchanged. Row SVERIF-FIX-R4-1 above covers it.
- D2.19, D7.3, D7.4: not closed here. They need the audit of row SVERIF-FIX-R4-2; no fresh independent points were added in this run.
- D1.22, D2.18: cannot be closed in this repository: no authorized upstream source is available (PROVENANCE.md).
