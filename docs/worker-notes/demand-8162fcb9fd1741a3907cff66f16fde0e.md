# Worker notes: PARAXIAL-RELEASE-WORKFLOW-AND-REGISTRY-TEXT

- Plan: replace .github/workflows/release.yml with the owner's text (trusted publishing, no secrets.).
- Update the release.yml tests in .github/workflows/gate-prerequisites.mjs (checkReleaseToken, the read test, the setup-coverage loop entry for release.yml) to the new contract, keeping their strength.
- Fix the CPAN / not-published sentences in the listed docs (docs/perl.md:1893 is the known one).
- Run node --test .github/workflows/gate-prerequisites.mjs and tools/gate.sh (offline).
