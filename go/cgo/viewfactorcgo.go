//go:build cgo

package viewfactorcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_viewfactor_capi.a -ldl -lpthread -lm
#include "ricemath_viewfactor.h"
typedef int32_t (*rm_fn)(void);
typedef rm_viewfactor_error_detail rm_detail;
// One trampoline per float type calls a C function of 2 to 4 scalar arguments.
#define RM_TRAMPOLINE(NAME, T) \
static int32_t NAME(rm_fn f, const T *a, int n, T *out, rm_detail *d) { \
	switch (n) { \
	case 2: return ((int32_t (*)(T, T, T *, rm_detail *))f)(a[0], a[1], out, d); \
	case 3: return ((int32_t (*)(T, T, T, T *, rm_detail *))f)(a[0], a[1], a[2], out, d); \
	default: return ((int32_t (*)(T, T, T, T, T *, rm_detail *))f)(a[0], a[1], a[2], a[3], out, d); \
	} \
}
RM_TRAMPOLINE(rm_call_f64, double)
RM_TRAMPOLINE(rm_call_f32, float)
*/
import "C"

import (
	"fmt"
	"strings"
	"unsafe"

	viewfactor "github.com/ricemath/ricemath-viewfactor-rust/go"
)

type scalar interface{ float32 | float64 }

// call runs one scalar C function. Each call has its own error record, so no state is shared.
func call[T scalar](f C.rm_fn, names string, a ...T) (T, error) {
	var out T
	var d C.rm_detail
	var st C.int32_t
	n := C.int(len(a))
	// unsafe use: G103: the C boundary takes the address of Go floats that hold no Go pointers.
	pa, po := unsafe.Pointer(&a[0]), unsafe.Pointer(&out)
	if _, wide := any(out).(float64); wide {
		st = C.rm_call_f64(f, (*C.double)(pa), n, (*C.double)(po), &d)
	} else {
		st = C.rm_call_f32(f, (*C.float)(pa), n, (*C.float)(po), &d)
	}
	return finish(out, st, &d, names)
}

// finish maps a status and an error record to a value or to an error of package viewfactor.
func finish[T scalar](out T, st C.int32_t, d *C.rm_detail, names string) (T, error) {
	if st == C.RM_VIEWFACTOR_OK {
		return out, nil
	}
	reason := C.GoString(&d.reason[0])
	switch C.rm_viewfactor_error_kind(st) {
	case C.RM_VIEWFACTOR_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if list := strings.Fields(names); st >= 256 && int(st>>8)-1 < len(list) {
			name = list[int(st>>8)-1]
		}
		return 0, &viewfactor.InvalidInputError{Name: name, Reason: reason}
	case C.RM_VIEWFACTOR_NO_VALUE:
		return 0, &viewfactor.NoValueError{Reason: reason}
	}
	return 0, fmt.Errorf("viewfactorcgo: %s (status %d): %s", C.GoString(C.rm_viewfactor_error_kind_name(st)), int(st), reason)
}

func fn2[T scalar](f C.rm_fn, n string) func(a, b T) (T, error) {
	return func(a, b T) (T, error) { return call(f, n, a, b) }
}

func fn3[T scalar](f C.rm_fn, n string) func(a, b, c T) (T, error) {
	return func(a, b, c T) (T, error) { return call(f, n, a, b, c) }
}

func fn4[T scalar](f C.rm_fn, n string) func(a, b, c, d T) (T, error) {
	return func(a, b, c, d T) (T, error) { return call(f, n, a, b, c, d) }
}

// ParallelRectanglesOffset calls parallel_rectangles_offset in Rust.
func ParallelRectanglesOffset(r1, r2 viewfactor.Rect[float64], z float64) (float64, error) {
	var out float64
	var d C.rm_detail
	// unsafe use: G103: Rect has the layout of rm_viewfactor_rect (four float64 fields).
	st := C.rm_viewfactor_parallel_rectangles_offset((*C.rm_viewfactor_rect)(unsafe.Pointer(&r1)), (*C.rm_viewfactor_rect)(unsafe.Pointer(&r2)), C.double(z), (*C.double)(&out), &d)
	return finish(out, st, &d, "r1 r2 z")
}

// ParallelRectanglesOffsetF32 calls parallel_rectangles_offset in Rust.
func ParallelRectanglesOffsetF32(r1, r2 viewfactor.Rect[float32], z float32) (float32, error) {
	var out float32
	var d C.rm_detail
	// unsafe use: G103: Rect has the layout of rm_viewfactor_rect_f32 (four float32 fields).
	st := C.rm_viewfactor_parallel_rectangles_offset_f32((*C.rm_viewfactor_rect_f32)(unsafe.Pointer(&r1)), (*C.rm_viewfactor_rect_f32)(unsafe.Pointer(&r2)), C.float(z), (*C.float)(&out), &d)
	return finish(out, st, &d, "r1 r2 z")
}

// SummationRemainder calls summation_remainder in Rust.
func SummationRemainder(k []float64) (float64, error) {
	var out float64
	var d C.rm_detail
	k = append(k[:len(k):len(k)], 0) // one spare element, so the pointer is never null
	// unsafe use: G103: the C boundary takes the address of Go floats that hold no Go pointers.
	st := C.rm_viewfactor_summation_remainder((*C.double)(unsafe.Pointer(&k[0])), C.size_t(len(k)-1), (*C.double)(&out), &d)
	return finish(out, st, &d, "known")
}

// SummationRemainderF32 calls summation_remainder in Rust.
func SummationRemainderF32(k []float32) (float32, error) {
	var out float32
	var d C.rm_detail
	k = append(k[:len(k):len(k)], 0) // one spare element, so the pointer is never null
	// unsafe use: G103: the C boundary takes the address of Go floats that hold no Go pointers.
	st := C.rm_viewfactor_summation_remainder_f32((*C.float)(unsafe.Pointer(&k[0])), C.size_t(len(k)-1), (*C.float)(&out), &d)
	return finish(out, st, &d, "known")
}

// The functions below call the Rust function of the same name through the C library.
// The F32 forms use float32. Each is a function value with the signature of package viewfactor.
var (
	Reciprocity                        = fn3[float64](C.rm_fn(C.rm_viewfactor_reciprocity), "f12 a1 a2")
	ReciprocityF32                     = fn3[float32](C.rm_fn(C.rm_viewfactor_reciprocity_f32), "f12 a1 a2")
	ParallelRectangles                 = fn3[float64](C.rm_fn(C.rm_viewfactor_parallel_rectangles), "a b c")
	ParallelRectanglesF32              = fn3[float32](C.rm_fn(C.rm_viewfactor_parallel_rectangles_f32), "a b c")
	PerpendicularRectangles            = fn3[float64](C.rm_fn(C.rm_viewfactor_perpendicular_rectangles), "w h l")
	PerpendicularRectanglesF32         = fn3[float32](C.rm_fn(C.rm_viewfactor_perpendicular_rectangles_f32), "w h l")
	CoaxialDisks                       = fn3[float64](C.rm_fn(C.rm_viewfactor_coaxial_disks), "r1 r2 h")
	CoaxialDisksF32                    = fn3[float32](C.rm_fn(C.rm_viewfactor_coaxial_disks_f32), "r1 r2 h")
	DiskToCoaxialAnnulus               = fn4[float64](C.rm_fn(C.rm_viewfactor_disk_to_coaxial_annulus), "r1 r_inner r_outer h")
	DiskToCoaxialAnnulusF32            = fn4[float32](C.rm_fn(C.rm_viewfactor_disk_to_coaxial_annulus_f32), "r1 r_inner r_outer h")
	CylinderEndToEnd                   = fn2[float64](C.rm_fn(C.rm_viewfactor_cylinder_end_to_end), "r h")
	CylinderEndToEndF32                = fn2[float32](C.rm_fn(C.rm_viewfactor_cylinder_end_to_end_f32), "r h")
	CylinderEndToSide                  = fn2[float64](C.rm_fn(C.rm_viewfactor_cylinder_end_to_side), "r h")
	CylinderEndToSideF32               = fn2[float32](C.rm_fn(C.rm_viewfactor_cylinder_end_to_side_f32), "r h")
	CylinderSideToEnd                  = fn2[float64](C.rm_fn(C.rm_viewfactor_cylinder_side_to_end), "r h")
	CylinderSideToEndF32               = fn2[float32](C.rm_fn(C.rm_viewfactor_cylinder_side_to_end_f32), "r h")
	CylinderSideToSelf                 = fn2[float64](C.rm_fn(C.rm_viewfactor_cylinder_side_to_self), "r h")
	CylinderSideToSelfF32              = fn2[float32](C.rm_fn(C.rm_viewfactor_cylinder_side_to_self_f32), "r h")
	SphereToCoaxialDisk                = fn2[float64](C.rm_fn(C.rm_viewfactor_sphere_to_coaxial_disk), "r h")
	SphereToCoaxialDiskF32             = fn2[float32](C.rm_fn(C.rm_viewfactor_sphere_to_coaxial_disk_f32), "r h")
	SphereToRectangleCorner            = fn3[float64](C.rm_fn(C.rm_viewfactor_sphere_to_rectangle_corner), "a b h")
	SphereToRectangleCornerF32         = fn3[float32](C.rm_fn(C.rm_viewfactor_sphere_to_rectangle_corner_f32), "a b h")
	ConcentricSpheres                  = fn2[float64](C.rm_fn(C.rm_viewfactor_concentric_spheres), "r_inner r_outer")
	ConcentricSpheresF32               = fn2[float32](C.rm_fn(C.rm_viewfactor_concentric_spheres_f32), "r_inner r_outer")
	CrossedStrings                     = fn3[float64](C.rm_fn(C.rm_viewfactor_crossed_strings), "crossed uncrossed w1")
	CrossedStringsF32                  = fn3[float32](C.rm_fn(C.rm_viewfactor_crossed_strings_f32), "crossed uncrossed w1")
	ParallelStrips                     = fn2[float64](C.rm_fn(C.rm_viewfactor_parallel_strips), "w h")
	ParallelStripsF32                  = fn2[float32](C.rm_fn(C.rm_viewfactor_parallel_strips_f32), "w h")
	StripsCommonEdge                   = fn3[float64](C.rm_fn(C.rm_viewfactor_strips_common_edge), "w1 w2 angle")
	StripsCommonEdgeF32                = fn3[float32](C.rm_fn(C.rm_viewfactor_strips_common_edge_f32), "w1 w2 angle")
	ParallelStripsOffset               = fn4[float64](C.rm_fn(C.rm_viewfactor_parallel_strips_offset), "w1 w2 s h")
	ParallelStripsOffsetF32            = fn4[float32](C.rm_fn(C.rm_viewfactor_parallel_strips_offset_f32), "w1 w2 s h")
	ParallelCylinders                  = fn2[float64](C.rm_fn(C.rm_viewfactor_parallel_cylinders), "r d")
	ParallelCylindersF32               = fn2[float32](C.rm_fn(C.rm_viewfactor_parallel_cylinders_f32), "r d")
	ConcentricCylinders                = fn2[float64](C.rm_fn(C.rm_viewfactor_concentric_cylinders), "r_inner r_outer")
	ConcentricCylindersF32             = fn2[float32](C.rm_fn(C.rm_viewfactor_concentric_cylinders_f32), "r_inner r_outer")
	PlaneToTubeRow                     = fn2[float64](C.rm_fn(C.rm_viewfactor_plane_to_tube_row), "d s")
	PlaneToTubeRowF32                  = fn2[float32](C.rm_fn(C.rm_viewfactor_plane_to_tube_row_f32), "d s")
	StripToCylinder                    = fn4[float64](C.rm_fn(C.rm_viewfactor_strip_to_cylinder), "r b1 b2 c")
	StripToCylinderF32                 = fn4[float32](C.rm_fn(C.rm_viewfactor_strip_to_cylinder_f32), "r b1 b2 c")
	ElementToParallelRectangle         = fn3[float64](C.rm_fn(C.rm_viewfactor_element_to_parallel_rectangle), "a b c")
	ElementToParallelRectangleF32      = fn3[float32](C.rm_fn(C.rm_viewfactor_element_to_parallel_rectangle_f32), "a b c")
	ElementToPerpendicularRectangle    = fn3[float64](C.rm_fn(C.rm_viewfactor_element_to_perpendicular_rectangle), "a b c")
	ElementToPerpendicularRectangleF32 = fn3[float32](C.rm_fn(C.rm_viewfactor_element_to_perpendicular_rectangle_f32), "a b c")
	ElementToCoaxialDisk               = fn2[float64](C.rm_fn(C.rm_viewfactor_element_to_coaxial_disk), "r h")
	ElementToCoaxialDiskF32            = fn2[float32](C.rm_fn(C.rm_viewfactor_element_to_coaxial_disk_f32), "r h")
	ElementToSphere                    = fn2[float64](C.rm_fn(C.rm_viewfactor_element_to_sphere), "r d")
	ElementToSphereF32                 = fn2[float32](C.rm_fn(C.rm_viewfactor_element_to_sphere_f32), "r d")
)
