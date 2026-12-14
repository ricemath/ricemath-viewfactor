# Contributing to viewfactor for Go

The Go code is a port. Behaviour comes from the Rust crate and `spec/` of the repository. A change starts there.

## Test

- In `go/`, run `go test ./...`.
- For everything, run `tools/gate.sh` in the repository. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The lint rules are in `.golangci.yml` in this folder.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` of the repository. The gate checks that they are the same. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-viewfactor/issues.
