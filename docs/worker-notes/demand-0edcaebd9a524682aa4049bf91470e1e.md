# Worker notes: PARAXIAL-RELEASE-WORKFLOW-AND-REGISTRY-TEXT

- Plan: release.yml already has the new text. Update release-test tests in gate-prerequisites.mjs (secrets/gate/id-token checks) to the new contract.
- Review finding: .git-msg/paraxial-release-workflow.txt is outside the packet scope; remove it from the branch (it is not needed).
- Then fix registry sentences in README.md, docs/go.md, go/README.md, go/INSTALL.md, docs/perl.md, perl/README.md and their tests; run tools/gate.sh.
