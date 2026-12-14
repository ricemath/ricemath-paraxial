Plan: fix gate failures: perl/t/20-docs.t tests 3-4 and perlcritic ProhibitComplexRegexes (line 52) in a perl/t file.
Done: split the long example regex in perl/t/20-docs.t into two qr// chunks. perlcritic and perltidy pass on all perl files.
Could not run prove here (no FFI::Platypus, no env var set allowed). Example 1 in docs/perl.md read by eye and fits the call signature.
