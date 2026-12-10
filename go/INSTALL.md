# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install the module

Get the latest version:

```sh
go get ricemath.com/paraxial@latest
```

Or get a fixed version:

```sh
go get ricemath.com/paraxial@v0.1.1
```

Import the package:

```go
import "ricemath.com/paraxial"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/paraxial"
)

func main() {
	fmt.Println(paraxial.Version)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-paraxial
cd ricemath-paraxial/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder cgo holds an optional package. It needs cgo and the C library of this repository. Its build tag is `ricemath_capi`. See [CONTRIBUTING.md](CONTRIBUTING.md).
