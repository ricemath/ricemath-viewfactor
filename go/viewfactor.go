package viewfactor

// Version is the library version.
const Version = "0.1.2"

// Float permits float32, float64, and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
