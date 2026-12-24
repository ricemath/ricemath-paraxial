Plan: survey excel/ and excel-xll/, scope doc; add _U functions. Large; maybe PARTIAL.
Approach: excel/src/measured.ts helper over f64.callMeasured; excel/tools/gen_u.mjs generates excel/src/functions_u.ts (22 reference-table functions); register.ts; functions.json regenerated; tests vs TSV; docs. XLL (C) after if time.
18:31:50 wrote measured.ts, gen_u.mjs, functions_u.ts, register edits, functions.json. next: tsc, tsx TSV test, docs, xll
18:33:09 uncertain.test.ts passes vs TSV. next: eslint/prettier, docs excel.md, then XLL
18:34:55 extended to 47 _U functions; next docs/excel.md Uncertainty section, docs.test filter, count test; then xll
18:35:26 excel add-in + docs/excel.md done and tests pass. XLL next
18:36:11 XLL: adding scalar U shapes (U2..U5) to xll.c/udf_list.h; harness+docs.inc/replay.inc coupling to check
18:36:23 CHANGELOG done; XLL _U not done (harness/docs.inc coupling). running docs rust tests
