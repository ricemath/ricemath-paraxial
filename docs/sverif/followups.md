KEY_TAIL: SVERIF-FIX-R3-1-WASM-GO-REPLAY-GAPS
TITLE: Paraxial SVERIF fix R3-1: wasm and Go replay gaps D5.3, D5.4, D5.6
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.3, D5.4, D5.6, D5.11). No ignored test is open; add replay tests for named wasm member parity, wasm rare statuses and per-row Go reason and order. Files it may change: wasm/tests, go/replay_test.go, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each named wasm member, when the replay runs, then it equals the generic call result within the route tolerance.
2. Given a wasm call with a null or bad argument, when the replay runs, then the status is NULL_POINTER or BAD_CALL.
3. Given each Go replay row with an error, when the test runs, then the reason and the validation order match the fixture.
4. Given the report, when it is read, then D5.3, D5.4 and D5.6 are yes or list the remaining gap.

KEY_TAIL: SVERIF-FIX-R3-2-CGO-XLL-RARE-STATUS
TITLE: Paraxial SVERIF fix R3-2: cgo and XLL rare-status replay D5.8, D5.11
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.8, D5.11). No ignored test is open; add rare-status checks for cgo and XLL. Files it may change: go/cgo tests, capi/tests, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a PANIC, UNKNOWN_ERROR or NULL_POINTER code, when the cgo test decodes it, then the error matches the C header.
2. Given the same codes, when the XLL decoder test runs, then each maps to the documented cell error.
3. Given the report, when it is read, then D5.8 and D5.11 are yes or list the remaining gap.
