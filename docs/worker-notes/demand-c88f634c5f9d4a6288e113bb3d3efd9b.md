start: add five mode functions to matlab, r, fortran, cobol, excel-xll via generators; replay tests on tests/data/modes.tsv; docs; CHANGELOG.
matlab done (gen_mex LATER list + int args, test_modes.m passes 324 rows). next: r, fortran, cobol, xll, docs, changelog
r done (gen_r regenerated, test-modes.R passes). next fortran
fortran done (gen: result name rc; check_modes.f90 324 rows). next cobol, xll
cobol done (modes.cob + check.sh, 488 parts ok; readme regen). next xll, docs, changelog, gate
- 2026-12-25T13:20:50Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: .git-msg/wip3.txt, CHANGELOG.md, cobol/README.md, cobol/check.sh, cobol/tests/modes.cob, docs/go.md, docs/worker-notes/demand-c88f634c5f9d4a6288e113bb3d3efd9b.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/modes.inc, excel-xll/tests/replay.inc.
- 2026-12-25T13:21:51Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: .git-msg/wip3.txt, CHANGELOG.md, cobol/README.md, cobol/check.sh, cobol/tests/modes.cob, docs/go.md, docs/worker-notes/demand-c88f634c5f9d4a6288e113bb3d3efd9b.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/modes.inc, excel-xll/tests/replay.inc.
