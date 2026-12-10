# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from spec/ in this repository. A change starts there. Then change the Go code to match.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` to check everything. The last line must be `GATE GREEN`.

## Format and lint

The Go steps of tools/gate.sh run `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The file .golangci.yml holds the lint settings. The formatters must print nothing.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-paraxial/issues.
