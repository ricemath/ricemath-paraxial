# Worker notes: PARAXIAL-PACKAGES-CARRY-LICENCE-TEXTS
- Plan: add tools/third_party_notices.py (from task text), run --write to build NOTICE last section, fix libm licence line in NOTICE, add gate --check step, copy NOTICE to go/fortran, copy license files into python/ for wheel, add tests.
- Keep changes small; run only focused tests.
- 23:36 wrote tools/third_party_notices.py; running --write
- 23:36 NOTICE --write done (377 lines). next: libm line, gate step, wheel copies, go test
- 23:37 NOTICE libm fixed, gate notice step, go/NOTICE copied, wheel copy lines edited; next: wheel dist-info compare, go test, CHANGELOG
- 23:37 wheel dist-info compare added to gate, go/notice_copy_test.go added; next: run focused checks, changelog
- 23:38 focused checks pass. Wheel build not run here. Committing.
