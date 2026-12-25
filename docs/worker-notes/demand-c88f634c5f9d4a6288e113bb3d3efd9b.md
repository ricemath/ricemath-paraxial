start: add five mode functions to matlab, r, fortran, cobol, excel-xll via generators; replay tests on tests/data/modes.tsv; docs; CHANGELOG.
matlab done (gen_mex LATER list + int args, test_modes.m passes 324 rows). next: r, fortran, cobol, xll, docs, changelog
r done (gen_r regenerated, test-modes.R passes). next fortran
fortran done (gen: result name rc; check_modes.f90 324 rows). next cobol, xll
cobol done (modes.cob + check.sh, 488 parts ok; readme regen). next xll, docs, changelog, gate
