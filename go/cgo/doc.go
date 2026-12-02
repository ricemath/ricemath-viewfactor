// Package viewfactorcgo calls the Rust code of ricemath-viewfactor through its C library.
// It is optional: the pure Go package viewfactor is the default and needs no cgo. This package needs cgo,
// a C compiler and the static library ("cargo build --release -p ricemath-viewfactor-capi" builds it first).
// With CGO_ENABLED=0 only this comment is built. It covers the 26 functions that the C header declares, with the
// names and signatures of package viewfactor (float64) and with the suffix F32 (float32). Errors are the types of
// package viewfactor. Each call has its own error record, so calls run concurrently without locks.
//
// These functions stay in the pure Go package only: AnnulusToCoaxialAnnulus, AnnulusToCoaxialDisk,
// CoaxialCylindersInnerToOuter, CoaxialCylindersOuterToEnd, CoaxialCylindersOuterToInner,
// CoaxialCylindersOuterToSelf, ElementToParallelAnnulusOffset, ElementToParallelDiskOffset,
// ElementToParallelRectangleOffset, ElementToPerpendicularRectangleOffset, GrayEnclosureHeatFlows,
// ParallelCylindersUnequal, PerpendicularRectanglesOffset, ReradiatingExchange, ShieldedPlatesExchange,
// SphereToCoaxialAnnulus, SphereToParallelRectangleOffset, SphereToTriangle, TwoSurfaceExchange.
package viewfactorcgo
