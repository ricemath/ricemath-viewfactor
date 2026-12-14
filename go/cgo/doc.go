// Package viewfactorcgo calls the Rust code of ricemath-viewfactor through its C library.
// It is optional: the pure Go package viewfactor is the default and needs no cgo. This package needs cgo,
// a C compiler and the static library ("cargo build --release -p ricemath-viewfactor-capi" builds it first).
// Without cgo and the ricemath_capi tag, only this comment is built. It covers the 26 functions that the C header declares, with the
// names and signatures of package viewfactor (float64) and with the suffix F32 (float32). Errors are the types of
// package viewfactor. Each call has its own error record, so calls run concurrently without locks.
// These stay in the pure Go package only: AnnulusToCoaxialAnnulus, AnnulusToCoaxialDisk, CoaxialCylindersInnerToOuter,
// CoaxialCylindersOuterToEnd, CoaxialCylindersOuterToInner, CoaxialCylindersOuterToSelf, ElementToParallelAnnulusOffset,
// ElementToParallelDiskOffset, ElementToParallelRectangleOffset, ElementToPerpendicularRectangleOffset,
// GrayEnclosureHeatFlows, ParallelCylindersUnequal, PerpendicularRectanglesOffset, ReradiatingExchange,
// ShieldedPlatesExchange, SphereToCoaxialAnnulus, SphereToParallelRectangleOffset, SphereToTriangle, TwoSurfaceExchange.
//
// This package is for tests in a clone of this repository. Build the C library first
// with cargo build --release -p ricemath-viewfactor-capi, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// This package does not work from the module cache.
package viewfactorcgo
