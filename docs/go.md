# Go package

## Units, domains and method basis

Every mapped view-factor function uses its Rust mathematical contract: all lengths
in one call use one unit, areas use its square, and 2D areas mean cross-section
lengths per unit axial length. Angles are radians; view factors, exchange factors
and emissivities are dimensionless. `gray_enclosure_heat_flows` takes emissive
power per area and returns outward heat flow in that unit times the area unit.

The [public-item audit](sverif/report.md) records each of the original 45 functions'
geometry constraints and spec/test mapping. Finite-input and argument-order rules
apply to both precisions. Invalid inputs and arithmetic failures follow this
binding's error representation described below. Exact geometric forms have no
empirical validity interval. Methods use local derivations and spec provenance;
original sources marked unread remain unread. Names, records, statuses, counts,
indices, addresses and version strings are unitless API contracts. `Rect`
coordinates use the call's length unit and require finite ordered bounds.

The 45-function audit is historical. Later cone/frustum and polygon exports,
number forms and batch APIs are additions where listed in this guide
and its declarations. Installation examples describe interfaces, not evidence
of publication or upstream numerical verification.


`go/` ports the original 45-function verification scope and later additions as package
`viewfactor`, using only the Go standard library.
The module is installed with `go get ricemath.com/viewfactor@latest`.

## Status

| Go part | Scope | Status |
|---|---|---|
| 1 | Module, floating types, errors, fixture reader | Done |
| 2 | Relations and enclosure exchange | Done |
| 3 | Rectangle pairs and offset rectangles | Done |
| 4 | Disks, annuli and differential elements | Done |
| 5 | Cylinder enclosures and coaxial cylinders | Done |
| 6 | Sphere views | Done |
| 7 | Strips and tubes in 2D | Done |
| 8 | Guide, checked examples and README link | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/viewfactor`; the imported
package is `viewfactor`. No third-party module is required.

Install the module from the module proxy. No `replace` line is needed:

```sh
go get ricemath.com/viewfactor@latest
```

The page [go/README.md](../go/README.md) is the user page. It is the page that pkg.go.dev shows.

Import the package in your Go source:

```go
import "ricemath.com/viewfactor"
```

Calls infer the floating type from their arguments, or accept an explicit `[float32]` or `[float64]` type
argument. Check the returned error before using the result.

## API

Rust snake_case function names become Go PascalCase names. Scalar functions return `(T, error)` instead of
`Result<T, Error>` and retain the Rust argument order. `GrayEnclosureHeatFlows` returns an `error` and writes
caller-provided output and workspace slices; `f` is row-major, `work` needs `n*(n+1)` entries, and `q` needs
exactly `n`. These slices must not overlap each other or inputs.

| Rust function | Go function |
|---|---|
| `cylinder_end_to_end` | `CylinderEndToEnd` |
| `cylinder_end_to_side` | `CylinderEndToSide` |
| `cylinder_side_to_end` | `CylinderSideToEnd` |
| `cylinder_side_to_self` | `CylinderSideToSelf` |
| `coaxial_cylinders_outer_to_inner` | `CoaxialCylindersOuterToInner` |
| `coaxial_cylinders_inner_to_outer` | `CoaxialCylindersInnerToOuter` |
| `coaxial_cylinders_outer_to_self` | `CoaxialCylindersOuterToSelf` |
| `coaxial_cylinders_outer_to_end` | `CoaxialCylindersOuterToEnd` |
| `coaxial_disks` | `CoaxialDisks` |
| `disk_to_coaxial_annulus` | `DiskToCoaxialAnnulus` |
| `annulus_to_coaxial_disk` | `AnnulusToCoaxialDisk` |
| `annulus_to_coaxial_annulus` | `AnnulusToCoaxialAnnulus` |
| `element_to_parallel_rectangle` | `ElementToParallelRectangle` |
| `element_to_perpendicular_rectangle` | `ElementToPerpendicularRectangle` |
| `element_to_coaxial_disk` | `ElementToCoaxialDisk` |
| `element_to_sphere` | `ElementToSphere` |
| `element_to_parallel_rectangle_offset` | `ElementToParallelRectangleOffset` |
| `element_to_perpendicular_rectangle_offset` | `ElementToPerpendicularRectangleOffset` |
| `element_to_parallel_disk_offset` | `ElementToParallelDiskOffset` |
| `element_to_parallel_annulus_offset` | `ElementToParallelAnnulusOffset` |
| `parallel_rectangles_offset` | `ParallelRectanglesOffset` |
| `perpendicular_rectangles_offset` | `PerpendicularRectanglesOffset` |
| `parallel_rectangles` | `ParallelRectangles` |
| `perpendicular_rectangles` | `PerpendicularRectangles` |
| `reciprocity` | `Reciprocity` |
| `summation_remainder` | `SummationRemainder` |
| `two_surface_exchange` | `TwoSurfaceExchange` |
| `reradiating_exchange` | `ReradiatingExchange` |
| `shielded_plates_exchange` | `ShieldedPlatesExchange` |
| `gray_enclosure_heat_flows` | `GrayEnclosureHeatFlows` |
| `sphere_to_coaxial_disk` | `SphereToCoaxialDisk` |
| `sphere_to_rectangle_corner` | `SphereToRectangleCorner` |
| `concentric_spheres` | `ConcentricSpheres` |
| `sphere_to_parallel_rectangle_offset` | `SphereToParallelRectangleOffset` |
| `sphere_to_coaxial_annulus` | `SphereToCoaxialAnnulus` |
| `sphere_to_triangle` | `SphereToTriangle` |
| `crossed_strings` | `CrossedStrings` |
| `parallel_strips` | `ParallelStrips` |
| `strips_common_edge` | `StripsCommonEdge` |
| `parallel_strips_offset` | `ParallelStripsOffset` |
| `parallel_cylinders` | `ParallelCylinders` |
| `concentric_cylinders` | `ConcentricCylinders` |
| `plane_to_tube_row` | `PlaneToTubeRow` |
| `strip_to_cylinder` | `StripToCylinder` |
| `parallel_cylinders_unequal` | `ParallelCylindersUnequal` |

| Rust type, variant or constant | Go name |
|---|---|
| `f32` | `float32` |
| `f64` | `float64` |
| `Float` | `Float` (`~float32 \| ~float64`, including defined types with these underlying types) |
| `Rect<T>` | `Rect[T]`, fields `X0`, `X1`, `Y0`, `Y1` for Rust `x0`, `x1`, `y0`, `y1` |
| `Error` | `error` interface, with the two concrete pointer types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`, fields `Name`, `Reason`; sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError`, field `Reason`; sentinel `ErrNoValue` |
| Crate version | `Version` |

View factors and exchange factors are dimensionless. Give every length in a call in the same unit; areas use
its square. For 2D configurations, the areas in reciprocity are emitting segment lengths. Angles are in
radians. The library does not convert units. For `GrayEnclosureHeatFlows`, `eb` is emissive power per area and
`q` is outward power in the matching units. Emissivities are dimensionless.

`Rect[T]` describes `[X0,X1]` by `[Y0,Y1]`, with `X0 < X1` and `Y0 < Y1`. For perpendicular offset rectangles,
the first lies in `z=0`; the second lies in `x=0`, with its `X` coordinate denoting `z`.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use `errors.Is(err, viewfactor.ErrInvalidInput)` or
`errors.Is(err, viewfactor.ErrNoValue)` to classify an error, including a wrapped error. Use `errors.As` with
a `*InvalidInputError` or `*NoValueError` variable to read its fields, as in the example below.

`InvalidInputError` reports an argument outside its domain, including NaN and infinity. Checks follow argument
order. `NoValueError` reports inputs that are valid individually but together give no computable value, such
as a reciprocity result greater than one or overflow in a ratio.

Their `Error()` texts match the Rust `Display` forms exactly:

```text
invalid input {name}: {reason}
no value: {reason}
```

The placeholders are replaced by `Name` and `Reason`. Errors are returned per call; there is no stored last
error. A successful call returns a nil error.

## Results and bits

The Go functions follow the Rust operation order, but Go's `math` transcendental algorithms differ from
Rust's `libm`. Go computes `float32` transcendental calls in `float64` before rounding back. Results can
therefore differ in the last bits and are not bit-identical between Go and Rust.

Go fixture replays use the same bounds as Rust: `abs(result - oracle) <= k * eps * scale`, with
`eps = 2^-52` for `float64` and `2^-23` for `float32`. Each row supplies `k` and `scale`, including
cancellation scales. These fixture tolerances do not promise relative accuracy for every geometry:
small or distant targets and thin annuli can lose precision through cancellation.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product and
prevents an architecture from fusing the operations into a fused multiply-add (FMA).

## Tests

Run `tools/gate.sh` from the repository root. Go tests replay `tests/fixtures/values.tsv` and
`values_f32.tsv`, plus these generated `tests/data/` tables and their `_f32.tsv` partners:

| Fixture tables |
|---|
| `annulus_pairs.tsv`, `coaxial_cylinders.tsv`, `element_disk_offset.tsv`, `element_offset.tsv` |
| `gray_exchange.tsv`, `gray_network.tsv`, `perp_offset.tsv` |
| `sphere_offset.tsv`, `unequal_tubes.tsv` |

The gate also checks geometric properties and both floating types. Its Go steps use the following commands
from `go/` (formatting commands run from the repository root):

```sh
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The lint configuration is `go/.golangci.yml`. From the repository root, `gofumpt -l go` and `goimports -l go`
must print nothing. The gate runs installed formatters and linters and reports missing tools as skipped. The
race detector requires a C compiler; without one the gate runs tests with `CGO_ENABLED=0`.

The gate cross builds with cgo disabled:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The `linux/s390x` build checks a big-endian target. Cross builds check compilation, without executing target
binaries. The gate uses `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off` and ends with `GATE GREEN` on
success.

Run the five examples and two document tests with `cd go && go test -race -run 'Example|Docs' -v ./...`.

`TestDocsGoHoldsTheExample` checks the marked code and output below against `go/example_test.go` and reports
the document line of an output mismatch. `TestDocsGoNamesEveryFunction` checks all 45 names against the
existing port map.

## Example

These snippets are the marked bodies of `ExampleCylinderEndToEnd` and `Example_errors` in
[go/example_test.go](../go/example_test.go). Run each snippet in its own `main` function, importing `fmt` and
`viewfactor` as above; the error example also imports `errors`. The executable examples use the first
successful fixture rows for their functions; the error example uses the first reciprocity `NoValue` row.
Numbers print with ten significant digits (`%.10g`).

```go
// Radius and height use the same length unit.
f, err := viewfactor.CylinderEndToEnd(1e-8, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("cylinder end to end: %.10g\n", f)
```

```go
_, err := viewfactor.Reciprocity(0.1, 1.0, 1e-6)
fmt.Printf("is no value: %t\n", errors.Is(err, viewfactor.ErrNoValue))
var detail *viewfactor.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
cylinder end to end: 1e-16
is no value: true
reason: the reciprocity result is greater than 1
```

## Uncertainty

These APIs are later additions to the historical 45-function audit above.

Every function above has a second form with the ending `U`, for inputs that have a standard deviation.
This section shows the plain call and the uncertain call side by side. Plain calls do not change: their
signatures and results are the same as before, and a test of the module fixes this.

For a plain call `F(a, b)`, the uncertain call is `FU(Measured{a, ua}, Measured{b, ub})`. It takes one
`Measured{Value, StdDev}` for each input, in the order of the plain function, and returns a `Result` with
`Value`, `StdDev`, `Gradient`, `Warning` and `Err`. `Value` has the bits of the plain result. A `StdDev` of 0
is an exact input. The ending `Propagate` takes slices of values and standard deviations and an optional
correlation matrix (nil is the identity). `ParallelRectanglesOffsetU` takes `MeasuredRect` bounds.

The plain call:

```go
f, err := viewfactor.CylinderEndToEnd(1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.10g\n", f)
```

The uncertain call, with 0.01 on the radius and 0.02 on the height:

```go
r, err := viewfactor.CylinderEndToEndU(
	viewfactor.Measured[float64]{Value: 1.0, StdDev: 0.01},
	viewfactor.Measured[float64]{Value: 2.0, StdDev: 0.02},
)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", r.Value)
fmt.Printf("std_dev: %.4g\n", r.StdDev)
```

```text
plain: 0.1715728753
value: 0.1715728753
std_dev: 0.003431
```

The value is the same in both calls. The output variance is the sum over i and j of
`g[i] g[j] u[i] u[j] r[i][j]`. A nominal value outside the range is an error, as in the plain call.

To read a warning: when the nominal value plus or minus 2 standard deviations leaves the range of an input,
the call returns the full result with a nil error and sets `Warning` to `near_limit: <input>`.

```go
r, err := viewfactor.ConeLateralToBaseU(viewfactor.Measured[float64]{Value: 1.5, StdDev: 0.05})
if err != nil {
	panic(err)
}
fmt.Println(r.Warning)
```

```text
near_limit: half_angle
```

To read an unavailable output: when the slope or the standard deviation is not finite, the call returns an
`*UnavailableError`. Read it with `errors.As`; `Reason` says why.

```go
_, err := viewfactor.ParallelCylindersU(
	viewfactor.Measured[float64]{Value: 1, StdDev: 0.01},
	viewfactor.Measured[float64]{Value: 2, StdDev: 0.01},
)
var ue *viewfactor.UnavailableError
if errors.As(err, &ue) {
	fmt.Println(ue.Reason)
}
```

```text
the slope of the output is not finite at this point
```

`errors.As` also reads `*BadStdDevError` and `*BadCorrelationError`. The code of these snippets is in
[go/example_uncertain_test.go](../go/example_uncertain_test.go), which runs it and checks the output.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## cgo package

Import path: `ricemath.com/viewfactor/cgo` (package `viewfactorcgo`). It is
optional: the pure Go package `viewfactor` is the default and needs no cgo. Build the static library first:

```sh
cargo build --release -p ricemath-viewfactor-capi
```

The package gives the Rust results themselves, through the C library, for the 26 functions that
`capi/include/ricemath_viewfactor.h` declares. The `float64` functions have the names and signatures of
package `viewfactor`; the `float32` functions add the suffix `F32`. Errors are the error types of package
`viewfactor`. Each call has its own error record, so calls run concurrently. With `CGO_ENABLED=0` only the
package comment is built. The tests of `go/cgo` check, on every row of the fixtures, that cgo and pure Go
agree within the fixture bounds.

One run of `go test -run '^$' -bench . -benchtime 200000x ./cgo/` (Intel Xeon E5-2650 v4):

| Benchmark | ns/op |
|---|---|
| CylinderEndToEndGo | 54.9 |
| CylinderEndToEndCgo | 647 |
| CrossedStringsGo | 86.0 |
| CrossedStringsCgo | 647 |

Choose the pure Go package unless you need the bit-exact Rust results: a cgo call costs about 600 ns more
than these Go calls and the build needs a C compiler and the Rust library.
