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
	//nolint:gosec // G103: the C boundary takes the address of Go floats that hold no Go pointers.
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

// ParallelRectanglesOffset calls the Rust function parallel_rectangles_offset through the C library.
func ParallelRectanglesOffset(r1, r2 viewfactor.Rect[float64], z float64) (float64, error) {
	var out float64
	var d C.rm_detail
	//nolint:gosec // G103: Rect has the layout of rm_viewfactor_rect (four float64 fields).
	st := C.rm_viewfactor_parallel_rectangles_offset((*C.rm_viewfactor_rect)(unsafe.Pointer(&r1)), (*C.rm_viewfactor_rect)(unsafe.Pointer(&r2)), C.double(z), (*C.double)(&out), &d)
	return finish(out, st, &d, "r1 r2 z")
}

// ParallelRectanglesOffsetF32 calls the Rust function parallel_rectangles_offset through the C library.
func ParallelRectanglesOffsetF32(r1, r2 viewfactor.Rect[float32], z float32) (float32, error) {
	var out float32
	var d C.rm_detail
	//nolint:gosec // G103: Rect has the layout of rm_viewfactor_rect_f32 (four float32 fields).
	st := C.rm_viewfactor_parallel_rectangles_offset_f32((*C.rm_viewfactor_rect_f32)(unsafe.Pointer(&r1)), (*C.rm_viewfactor_rect_f32)(unsafe.Pointer(&r2)), C.float(z), (*C.float)(&out), &d)
	return finish(out, st, &d, "r1 r2 z")
}

// known returns a non-null pointer, also for an empty slice (the C library rejects null).
func known[T scalar](k []T) unsafe.Pointer {
	if len(k) == 0 {
		return unsafe.Pointer(new(T)) //nolint:gosec // G103: C boundary, a pointer to one float.
	}
	return unsafe.Pointer(&k[0]) //nolint:gosec // G103: C boundary, a pointer to the first float.
}

// SummationRemainder calls the Rust function summation_remainder through the C library.
func SummationRemainder(k []float64) (float64, error) {
	var out float64
	var d C.rm_detail
	st := C.rm_viewfactor_summation_remainder((*C.double)(known(k)), C.size_t(len(k)), (*C.double)(&out), &d)
	return finish(out, st, &d, "known")
}

// SummationRemainderF32 calls the Rust function summation_remainder through the C library.
func SummationRemainderF32(k []float32) (float32, error) {
	var out float32
	var d C.rm_detail
	st := C.rm_viewfactor_summation_remainder_f32((*C.float)(known(k)), C.size_t(len(k)), (*C.float)(&out), &d)
	return finish(out, st, &d, "known")
}

// Reciprocity calls the Rust function reciprocity through the C library.
func Reciprocity(f12, a1, a2 float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_reciprocity), "f12 a1 a2", f12, a1, a2)
}

// ReciprocityF32 calls the Rust function reciprocity through the C library.
func ReciprocityF32(f12, a1, a2 float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_reciprocity_f32), "f12 a1 a2", f12, a1, a2)
}

// ParallelRectangles calls the Rust function parallel_rectangles through the C library.
func ParallelRectangles(a, b, c float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_rectangles), "a b c", a, b, c)
}

// ParallelRectanglesF32 calls the Rust function parallel_rectangles through the C library.
func ParallelRectanglesF32(a, b, c float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_rectangles_f32), "a b c", a, b, c)
}

// PerpendicularRectangles calls the Rust function perpendicular_rectangles through the C library.
func PerpendicularRectangles(w, h, l float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_perpendicular_rectangles), "w h l", w, h, l)
}

// PerpendicularRectanglesF32 calls the Rust function perpendicular_rectangles through the C library.
func PerpendicularRectanglesF32(w, h, l float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_perpendicular_rectangles_f32), "w h l", w, h, l)
}

// CoaxialDisks calls the Rust function coaxial_disks through the C library.
func CoaxialDisks(r1, r2, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_coaxial_disks), "r1 r2 h", r1, r2, h)
}

// CoaxialDisksF32 calls the Rust function coaxial_disks through the C library.
func CoaxialDisksF32(r1, r2, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_coaxial_disks_f32), "r1 r2 h", r1, r2, h)
}

// DiskToCoaxialAnnulus calls the Rust function disk_to_coaxial_annulus through the C library.
func DiskToCoaxialAnnulus(r1, rInner, rOuter, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_disk_to_coaxial_annulus), "r1 r_inner r_outer h", r1, rInner, rOuter, h)
}

// DiskToCoaxialAnnulusF32 calls the Rust function disk_to_coaxial_annulus through the C library.
func DiskToCoaxialAnnulusF32(r1, rInner, rOuter, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_disk_to_coaxial_annulus_f32), "r1 r_inner r_outer h", r1, rInner, rOuter, h)
}

// CylinderEndToEnd calls the Rust function cylinder_end_to_end through the C library.
func CylinderEndToEnd(r, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_end_to_end), "r h", r, h)
}

// CylinderEndToEndF32 calls the Rust function cylinder_end_to_end through the C library.
func CylinderEndToEndF32(r, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_end_to_end_f32), "r h", r, h)
}

// CylinderEndToSide calls the Rust function cylinder_end_to_side through the C library.
func CylinderEndToSide(r, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_end_to_side), "r h", r, h)
}

// CylinderEndToSideF32 calls the Rust function cylinder_end_to_side through the C library.
func CylinderEndToSideF32(r, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_end_to_side_f32), "r h", r, h)
}

// CylinderSideToEnd calls the Rust function cylinder_side_to_end through the C library.
func CylinderSideToEnd(r, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_side_to_end), "r h", r, h)
}

// CylinderSideToEndF32 calls the Rust function cylinder_side_to_end through the C library.
func CylinderSideToEndF32(r, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_side_to_end_f32), "r h", r, h)
}

// CylinderSideToSelf calls the Rust function cylinder_side_to_self through the C library.
func CylinderSideToSelf(r, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_side_to_self), "r h", r, h)
}

// CylinderSideToSelfF32 calls the Rust function cylinder_side_to_self through the C library.
func CylinderSideToSelfF32(r, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_cylinder_side_to_self_f32), "r h", r, h)
}

// SphereToCoaxialDisk calls the Rust function sphere_to_coaxial_disk through the C library.
func SphereToCoaxialDisk(r, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_sphere_to_coaxial_disk), "r h", r, h)
}

// SphereToCoaxialDiskF32 calls the Rust function sphere_to_coaxial_disk through the C library.
func SphereToCoaxialDiskF32(r, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_sphere_to_coaxial_disk_f32), "r h", r, h)
}

// SphereToRectangleCorner calls the Rust function sphere_to_rectangle_corner through the C library.
func SphereToRectangleCorner(a, b, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_sphere_to_rectangle_corner), "a b h", a, b, h)
}

// SphereToRectangleCornerF32 calls the Rust function sphere_to_rectangle_corner through the C library.
func SphereToRectangleCornerF32(a, b, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_sphere_to_rectangle_corner_f32), "a b h", a, b, h)
}

// ConcentricSpheres calls the Rust function concentric_spheres through the C library.
func ConcentricSpheres(rInner, rOuter float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_concentric_spheres), "r_inner r_outer", rInner, rOuter)
}

// ConcentricSpheresF32 calls the Rust function concentric_spheres through the C library.
func ConcentricSpheresF32(rInner, rOuter float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_concentric_spheres_f32), "r_inner r_outer", rInner, rOuter)
}

// CrossedStrings calls the Rust function crossed_strings through the C library.
func CrossedStrings(crossed, uncrossed, w1 float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_crossed_strings), "crossed uncrossed w1", crossed, uncrossed, w1)
}

// CrossedStringsF32 calls the Rust function crossed_strings through the C library.
func CrossedStringsF32(crossed, uncrossed, w1 float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_crossed_strings_f32), "crossed uncrossed w1", crossed, uncrossed, w1)
}

// ParallelStrips calls the Rust function parallel_strips through the C library.
func ParallelStrips(w, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_strips), "w h", w, h)
}

// ParallelStripsF32 calls the Rust function parallel_strips through the C library.
func ParallelStripsF32(w, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_strips_f32), "w h", w, h)
}

// StripsCommonEdge calls the Rust function strips_common_edge through the C library.
func StripsCommonEdge(w1, w2, angle float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_strips_common_edge), "w1 w2 angle", w1, w2, angle)
}

// StripsCommonEdgeF32 calls the Rust function strips_common_edge through the C library.
func StripsCommonEdgeF32(w1, w2, angle float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_strips_common_edge_f32), "w1 w2 angle", w1, w2, angle)
}

// ParallelStripsOffset calls the Rust function parallel_strips_offset through the C library.
func ParallelStripsOffset(w1, w2, s, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_strips_offset), "w1 w2 s h", w1, w2, s, h)
}

// ParallelStripsOffsetF32 calls the Rust function parallel_strips_offset through the C library.
func ParallelStripsOffsetF32(w1, w2, s, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_strips_offset_f32), "w1 w2 s h", w1, w2, s, h)
}

// ParallelCylinders calls the Rust function parallel_cylinders through the C library.
func ParallelCylinders(r, d float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_cylinders), "r d", r, d)
}

// ParallelCylindersF32 calls the Rust function parallel_cylinders through the C library.
func ParallelCylindersF32(r, d float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_parallel_cylinders_f32), "r d", r, d)
}

// ConcentricCylinders calls the Rust function concentric_cylinders through the C library.
func ConcentricCylinders(rInner, rOuter float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_concentric_cylinders), "r_inner r_outer", rInner, rOuter)
}

// ConcentricCylindersF32 calls the Rust function concentric_cylinders through the C library.
func ConcentricCylindersF32(rInner, rOuter float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_concentric_cylinders_f32), "r_inner r_outer", rInner, rOuter)
}

// PlaneToTubeRow calls the Rust function plane_to_tube_row through the C library.
func PlaneToTubeRow(d, s float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_plane_to_tube_row), "d s", d, s)
}

// PlaneToTubeRowF32 calls the Rust function plane_to_tube_row through the C library.
func PlaneToTubeRowF32(d, s float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_plane_to_tube_row_f32), "d s", d, s)
}

// StripToCylinder calls the Rust function strip_to_cylinder through the C library.
func StripToCylinder(r, b1, b2, c float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_strip_to_cylinder), "r b1 b2 c", r, b1, b2, c)
}

// StripToCylinderF32 calls the Rust function strip_to_cylinder through the C library.
func StripToCylinderF32(r, b1, b2, c float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_strip_to_cylinder_f32), "r b1 b2 c", r, b1, b2, c)
}

// ElementToParallelRectangle calls the Rust function element_to_parallel_rectangle through the C library.
func ElementToParallelRectangle(a, b, c float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_parallel_rectangle), "a b c", a, b, c)
}

// ElementToParallelRectangleF32 calls the Rust function element_to_parallel_rectangle through the C library.
func ElementToParallelRectangleF32(a, b, c float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_parallel_rectangle_f32), "a b c", a, b, c)
}

// ElementToPerpendicularRectangle calls the Rust function element_to_perpendicular_rectangle through the C library.
func ElementToPerpendicularRectangle(a, b, c float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_perpendicular_rectangle), "a b c", a, b, c)
}

// ElementToPerpendicularRectangleF32 calls the Rust function element_to_perpendicular_rectangle through the C library.
func ElementToPerpendicularRectangleF32(a, b, c float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_perpendicular_rectangle_f32), "a b c", a, b, c)
}

// ElementToCoaxialDisk calls the Rust function element_to_coaxial_disk through the C library.
func ElementToCoaxialDisk(r, h float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_coaxial_disk), "r h", r, h)
}

// ElementToCoaxialDiskF32 calls the Rust function element_to_coaxial_disk through the C library.
func ElementToCoaxialDiskF32(r, h float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_coaxial_disk_f32), "r h", r, h)
}

// ElementToSphere calls the Rust function element_to_sphere through the C library.
func ElementToSphere(r, d float64) (float64, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_sphere), "r d", r, d)
}

// ElementToSphereF32 calls the Rust function element_to_sphere through the C library.
func ElementToSphereF32(r, d float32) (float32, error) {
	return call(C.rm_fn(C.rm_viewfactor_element_to_sphere_f32), "r d", r, d)
}
