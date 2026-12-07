# Worker notes: PARAXIAL-SVERIF-FIX-R3-2-CGO-XLL-RARE-STATUS
Plan: add rare-status (PANIC, UNKNOWN_ERROR, NULL_POINTER) decode checks for cgo and XLL,
then update D5.8 / D5.11 in docs/sverif/report.md. Scope lists capi/tests, report, gate.sh.
Keep tools/gate.sh green.
- read cgo result(), xll.c output(); rare kinds map to fmt error / #VALUE!. Next: Go test + capi/tests/xll_status.c in gate
- cgo TestRareStatusDecode passes. Next: capi/tests/xll_status.c under wine via gate
- report updated (D5.8 yes, D5.11 lists remaining gap). wine run needs gate; running tools/gate.sh next
- 2026-12-07T05:32:41Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: capi/tests/xll_status.c, docs/sverif/report.md, docs/worker-notes/demand-2dca3a5ab5c340158ad48f3e46eb4ed0.md, go/cgo/rare_status_test.go, tools/gate.sh.
- 2026-12-07T05:33:41Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: capi/tests/xll_status.c, docs/sverif/report.md, docs/worker-notes/demand-2dca3a5ab5c340158ad48f3e46eb4ed0.md, go/cgo/rare_status_test.go, tools/gate.sh.
- 2026-12-07T05:34:42Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: capi/tests/xll_status.c, docs/sverif/report.md, docs/worker-notes/demand-2dca3a5ab5c340158ad48f3e46eb4ed0.md, go/cgo/rare_status_test.go, tools/gate.sh.
- 2026-12-07T05:35:42Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: capi/tests/xll_status.c, docs/sverif/report.md, docs/worker-notes/demand-2dca3a5ab5c340158ad48f3e46eb4ed0.md, go/cgo/rare_status_test.go, tools/gate.sh.
- 2026-12-07T05:36:43Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: capi/tests/xll_status.c, docs/sverif/report.md, docs/worker-notes/demand-2dca3a5ab5c340158ad48f3e46eb4ed0.md, go/cgo/rare_status_test.go, tools/gate.sh.
- 2026-12-07T05:37:43Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: capi/tests/xll_status.c, docs/sverif/report.md, docs/worker-notes/demand-2dca3a5ab5c340158ad48f3e46eb4ed0.md, go/cgo/rare_status_test.go, tools/gate.sh.
- tools/gate.sh exit 0, GATE GREEN; cgo and XLL rare-status tests pass. Done.
