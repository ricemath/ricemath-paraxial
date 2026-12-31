# Open findings after the last-fixes recheck

Grade B, independently rechecked on 2026-12-31 against base
`721715f45dd70fe017476e6fc35b799dcee54db4`.
The current statement results and command evidence are in [report.md](report.md).
No implementation repair or fixture regeneration was made by this recheck.

- F1 (B), D1.22 and upstream D2.18: no authorized upstream optics API or
  book/paper copy is supplied. PROVENANCE.md records rayoptics as not read.
  An authorized source is needed before an API inventory or upstream comparison
  can close this limit. The passing numpy X audit does not supply that evidence.
- F4 (B): PLAN.md adjustment 2 and its later list still classify implemented
  extensions as later work. The report reconciles the original 16-spec surface;
  the current spec check counts 18 specs and 57 implemented functions. The
  protected plan remains unchanged. An owner-authorized plan correction is
  separate work; there is no missing implementation finding here.
- F5 (B), D7.3: replay bounds and passing properties do not prove that all
  historical property budgets were derived before examining crate error.
  See repair-audit.md for the unsupported constants. Contemporaneous independent
  derivations would be needed to certify that history; new independently budgeted
  properties could improve current verification without proving the old claim.
- F6 (B), D7.2 and GRIN D2.18: the GRIN generator imports scipy.linalg.expm,
  but the provenance register has no authorized SciPy source/licence record.
  Record authorized evidence before using that source. This recheck did not
  execute the generator, invent a licence review or regenerate its fixtures.
- F7 (B), D7.7: the current full gate must run in merge tests and return exit 0
  with final line GATE GREEN. This run explicitly forbids whole-gate commands;
  focused passing tests and old gate results do not certify the current head.
  The DOD structure check passes (117 unique rows, 131 lines).

F2's XLL documentation repair is confirmed by the focused Windows decoder
(exit 0, xll status decoder: OK). F3's boundary coverage is also closed with
the command evidence in report.md. D2.19 and D7.4 are closed for the
DOD's original 16-spec audit surface. Newer APIs are outside that numerical audit.

Optional tool evidence remains limited: cargo-public-api is unavailable; the
installed cargo-llvm-cov command was not used because coverage is reserved for
merge tests. Neither is substituted for a source comparison or a current gate.
