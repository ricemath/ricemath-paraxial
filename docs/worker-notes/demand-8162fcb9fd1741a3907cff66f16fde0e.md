# Worker notes: PARAXIAL-RELEASE-WORKFLOW-AND-REGISTRY-TEXT

- Plan: replace .github/workflows/release.yml with the owner's text (trusted publishing, no secrets.).
- Update the release.yml tests in .github/workflows/gate-prerequisites.mjs (checkReleaseToken, the read test, the setup-coverage loop entry for release.yml) to the new contract, keeping their strength.
- Fix the CPAN / not-published sentences in the listed docs (docs/perl.md:1893 is the known one).
- Run node --test .github/workflows/gate-prerequisites.mjs and tools/gate.sh (offline).
- Done: release.yml replaced; gate-prerequisites.mjs release tests updated; perl.md:1893 and release-checklist sentences fixed.
- node --test gate-prerequisites.mjs: 111 pass, 0 fail.
- tools/gate.sh: the run was refused by the permission prompt (not approved), so GATE GREEN is NOT verified here.
- Left unchanged: release-checklist-0.1.md line 3 "Nothing is published" (describes the Rust crate, not in the owner text).
