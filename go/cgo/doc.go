// Package viewfactorcgo calls the Rust code of ricemath-viewfactor through its C library.
//
// It is optional. The pure Go package viewfactor is the default and needs no cgo.
// This package needs cgo, a C compiler and the static library, which is built first with
// "cargo build --release -p ricemath-viewfactor-capi". With CGO_ENABLED=0 only this
// comment is built.
//
// It covers the 26 functions that the C header declares, as float64 functions with the
// names and signatures of package viewfactor and as float32 functions with the suffix F32.
// Rect is the type of package viewfactor. Errors are the types of package viewfactor:
// *viewfactor.InvalidInputError and *viewfactor.NoValueError. A null pointer, a panic or an
// unknown error gives an error that names the status. Each call has its own error record,
// so calls run concurrently without locks.
//
// These functions stay in the pure Go package only (the C library has no function for them):
// AnnulusToCoaxialAnnulus, AnnulusToCoaxialDisk, CoaxialCylindersInnerToOuter,
// CoaxialCylindersOuterToEnd, CoaxialCylindersOuterToInner, CoaxialCylindersOuterToSelf,
// ElementToParallelAnnulusOffset, ElementToParallelDiskOffset,
// ElementToParallelRectangleOffset, ElementToPerpendicularRectangleOffset,
// GrayEnclosureHeatFlows, ParallelCylindersUnequal, PerpendicularRectanglesOffset,
// ReradiatingExchange, ShieldedPlatesExchange, SphereToCoaxialAnnulus,
// SphereToParallelRectangleOffset, SphereToTriangle, TwoSurfaceExchange.
package viewfactorcgo
