package viewfactor

import (
	"math"
	"strings"
	"testing"
)

func TestCoaxialDisksAndElementToParallelRectangleReplays(t *testing.T) {
	diskElementReplays[float64](t)
	diskElementReplays[float32](t)
}

// Given generated reference tables, when each function is replayed in both types,
// then every oracle, quadrature, and error row passes with exact coverage counts.
func diskElementReplays[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, path, columns       string
		rows, errors, errors32, x int
		f                         func([]T) (T, error)
	}{
		{"coaxial_disks", "../tests/fixtures/values", "a1 a2 a3", 44, 12, 12, 8, func(a []T) (T, error) { return CoaxialDisks(a[0], a[1], a[2]) }},
		{"disk_to_coaxial_annulus", "../tests/fixtures/values", "a1 a2 a3 a4", 39, 17, 17, 0, func(a []T) (T, error) { return DiskToCoaxialAnnulus(a[0], a[1], a[2], a[3]) }},
		{"annulus_to_coaxial_disk", "../tests/data/annulus_pairs", "a1 a2 a3 a4", 12, 4, 4, 4, func(a []T) (T, error) { return AnnulusToCoaxialDisk(a[0], a[1], a[2], a[3]) }},
		{"annulus_to_coaxial_annulus", "../tests/data/annulus_pairs", "a1 a2 a3 a4 a5", 12, 4, 4, 4, func(a []T) (T, error) { return AnnulusToCoaxialAnnulus(a[0], a[1], a[2], a[3], a[4]) }},
		{"element_to_parallel_rectangle", "../tests/fixtures/values", "a1 a2 a3", 65, 12, 12, 0, func(a []T) (T, error) { return ElementToParallelRectangle(a[0], a[1], a[2]) }},
		{"element_to_perpendicular_rectangle", "../tests/fixtures/values", "a1 a2 a3", 68, 12, 12, 8, func(a []T) (T, error) { return ElementToPerpendicularRectangle(a[0], a[1], a[2]) }},
		{"element_to_coaxial_disk", "../tests/fixtures/values", "a1 a2", 21, 8, 8, 8, func(a []T) (T, error) { return ElementToCoaxialDisk(a[0], a[1]) }},
		{"element_to_sphere", "../tests/fixtures/values", "a1 a2", 19, 10, 10, 0, func(a []T) (T, error) { return ElementToSphere(a[0], a[1]) }},
		{"element_to_parallel_rectangle_offset", "../tests/data/element_offset", "a1 a2 a3 a4 a5", 20, 4, 5, 8, func(a []T) (T, error) { return ElementToParallelRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }},
		{"element_to_perpendicular_rectangle_offset", "../tests/data/element_offset", "a1 a2 a3 a4 a5", 20, 4, 5, 8, func(a []T) (T, error) { return ElementToPerpendicularRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }},
		{"element_to_parallel_disk_offset", "../tests/data/element_disk_offset", "a1 a2 a3", 40, 15, 15, 8, func(a []T) (T, error) { return ElementToParallelDiskOffset(a[0], a[1], a[2]) }},
		{"element_to_parallel_annulus_offset", "../tests/data/element_disk_offset", "a1 a2 a3 a4", 46, 21, 21, 8, func(a []T) (T, error) { return ElementToParallelAnnulusOffset(a[0], a[1], a[2], a[3]) }},
	} {
		t.Run(tc.name+suffix[T](), func(t *testing.T) {
			r := replayTable(t, tc.path+suffix[T]()+".tsv", tc.name, strings.Fields(tc.columns), tc.f, false)
			wantErrors, wantX := tc.errors, tc.x
			if is32[T]() {
				wantErrors, wantX = tc.errors32, 0
			}
			t.Logf("%s%s: %+v", tc.name, suffix[T](), r)
			check(t, r.rows == tc.rows && r.errorRows == wantErrors && r.xRows == wantX, r)
		})
	}
}
