# PARAXIAL-REFACTORY-12 lens-test seidel-test

Plan: clear the two `go::misspell` sites on the public name `axial_colour` in `go/lens_test.go` and `go/seidel_test.go`. The string must stay equal to the Rust `pub fn` and the fixture key, so a public rename is forbidden. Behaviour and arithmetic stay the same. Baseline has no Go rows for these files.

Next: confirm `golangci-lint` flags those lines, then fix the source without a new lint exception.
