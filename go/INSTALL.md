# Install viewfactor for Go

## Requirements

- Go 1.24 or newer (the `go` line of `go.mod`).
- No C compiler. The package is pure Go and uses only the standard library.

## Install

Get the newest release:

```sh
go get ricemath.com/viewfactor@latest
```

Get a fixed version:

```sh
go get ricemath.com/viewfactor@v0.1.1
```

Import the package:

```go
import "ricemath.com/viewfactor"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/viewfactor"
)

func main() {
	f, _ := viewfactor.ParallelRectangles(1.0, 1.0, 1.0)
	fmt.Printf("%.6f\n", f)
}
```

The program prints `0.199825`.

## Direct access

When you set `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository, and Go reads that from version 1.25.

## Build without network

Run `go mod vendor` in your program. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-viewfactor
cd ricemath-viewfactor/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo/` holds the optional package `viewfactorcgo`. It calls the Rust code through the C library. It builds only with cgo and the tag `ricemath_capi`. See [CONTRIBUTING.md](CONTRIBUTING.md).
