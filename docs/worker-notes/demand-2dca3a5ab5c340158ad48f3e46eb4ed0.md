# Worker notes: PARAXIAL-SVERIF-FIX-R3-2-CGO-XLL-RARE-STATUS
Plan: add rare-status (PANIC, UNKNOWN_ERROR, NULL_POINTER) decode checks for cgo and XLL,
then update D5.8 / D5.11 in docs/sverif/report.md. Scope lists capi/tests, report, gate.sh.
Keep tools/gate.sh green.
- read cgo result(), xll.c output(); rare kinds map to fmt error / #VALUE!. Next: Go test + capi/tests/xll_status.c in gate
- cgo TestRareStatusDecode passes. Next: capi/tests/xll_status.c under wine via gate
- report updated (D5.8 yes, D5.11 lists remaining gap). wine run needs gate; running tools/gate.sh next
