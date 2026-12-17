# PARAXIAL-REFACTORY-12 lens-test seidel-test

Plan: clear the two `go::misspell` sites on the public name `axial_colour` in `go/lens_test.go` and `go/seidel_test.go`. The string must stay equal to the Rust `pub fn` and the fixture key, so a public rename is forbidden. Behaviour and arithmetic stay the same. Baseline has no Go rows for these files.

Next: confirm `golangci-lint` flags those lines, then fix the source without a new lint exception.
- 2026-12-17T10:59:41Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-a2d77c85d9c243a498bdb7ec023faa15.md.
