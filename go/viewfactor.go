// Package viewfactor provides radiation view factors (configuration factors).
// It ports the Rust crate ricemath-viewfactor in this repository.
// Lengths in one call use one unit; view factors depend only on their ratios.
// Angles are in radians.
package viewfactor

// Version is the library version.
const Version = "0.1.0"

// Float permits float32, float64, and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
