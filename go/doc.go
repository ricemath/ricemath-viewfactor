// Package viewfactor calculates radiation view factors (configuration factors).
//
// A view factor is the share of the radiation that leaves one surface and lands on another surface.
// It is a number from 0 to 1 with no unit. The package also gives enclosure and exchange relations
// for grey surfaces. It ports the Rust crate ricemath-viewfactor of this repository: behaviour comes
// from the Rust crate and spec/.
//
// The package is pure Go. It uses only the standard library. It needs no cgo and no other module.
//
// # Types
//
// Each function accepts float32 and float64, and defined types with these base types.
// The type [Float] names this set. [Rect] is a rectangle with X0 < X1 and Y0 < Y1.
// All lengths in one call use one unit. Angles are in radians.
//
// # Errors
//
// Each function, except [GrayEnclosureHeatFlows], returns a number and an error.
// Check the error before you use the number. Use [errors.Is] with [ErrInvalidInput] or [ErrNoValue]
// to find the kind of error. Use [errors.As] with [*InvalidInputError] or [*NoValueError]
// to read the fields.
//
// # Examples
//
// See the examples of this package, and the README.md of the module folder,
// for one program for each function.
package viewfactor
