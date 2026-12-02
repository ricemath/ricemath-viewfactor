package viewfactor

import (
	"math"
	"testing"
)

func TestElementToParallelRectangleReplay(t *testing.T) {
	replayElementToParallelRectangle[float64](t)
	replayElementToParallelRectangle[float32](t)
}

func replayElementToParallelRectangle[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_parallel_rectangle", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return ElementToParallelRectangle(a[0], a[1], a[2]) }, false)
	t.Logf("element_to_parallel_rectangle%s: %+v", suffix[T](), r)
	wantX := 0
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 65 && r.errorRows == 12 && r.xRows == wantX, r)
}

func TestElementToPerpendicularRectangleReplay(t *testing.T) {
	replayElementToPerpendicularRectangle[float64](t)
	replayElementToPerpendicularRectangle[float32](t)
}

func replayElementToPerpendicularRectangle[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_perpendicular_rectangle", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return ElementToPerpendicularRectangle(a[0], a[1], a[2]) }, false)
	t.Logf("element_to_perpendicular_rectangle%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 68 && r.errorRows == 12 && r.xRows == wantX, r)
}

func TestElementToCoaxialDiskReplay(t *testing.T) {
	replayElementToCoaxialDisk[float64](t)
	replayElementToCoaxialDisk[float32](t)
}

func replayElementToCoaxialDisk[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_coaxial_disk", []string{"a1", "a2"}, func(a []T) (T, error) { return ElementToCoaxialDisk(a[0], a[1]) }, false)
	t.Logf("element_to_coaxial_disk%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 21 && r.errorRows == 8 && r.xRows == wantX, r)
}

func TestElementToSphereReplay(t *testing.T) {
	replayElementToSphere[float64](t)
	replayElementToSphere[float32](t)
}

func replayElementToSphere[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_sphere", []string{"a1", "a2"}, func(a []T) (T, error) { return ElementToSphere(a[0], a[1]) }, false)
	t.Logf("element_to_sphere%s: %+v", suffix[T](), r)
	wantX := 0
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 19 && r.errorRows == 10 && r.xRows == wantX, r)
}

func TestElementToParallelRectangleOffsetReplay(t *testing.T) {
	replayElementToParallelRectangleOffset[float64](t)
	replayElementToParallelRectangleOffset[float32](t)
}

func replayElementToParallelRectangleOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_offset"+suffix[T]()+".tsv", "element_to_parallel_rectangle_offset", []string{"a1", "a2", "a3", "a4", "a5"}, func(a []T) (T, error) { return ElementToParallelRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }, false)
	t.Logf("element_to_parallel_rectangle_offset%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 20 && r.errorRows == 4 && r.xRows == wantX, r)
}

func TestElementToPerpendicularRectangleOffsetReplay(t *testing.T) {
	replayElementToPerpendicularRectangleOffset[float64](t)
	replayElementToPerpendicularRectangleOffset[float32](t)
}

func replayElementToPerpendicularRectangleOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_offset"+suffix[T]()+".tsv", "element_to_perpendicular_rectangle_offset", []string{"a1", "a2", "a3", "a4", "a5"}, func(a []T) (T, error) { return ElementToPerpendicularRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }, false)
	t.Logf("element_to_perpendicular_rectangle_offset%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 20 && r.errorRows == 4 && r.xRows == wantX, r)
}

func TestElementToParallelDiskOffsetReplay(t *testing.T) {
	replayElementToParallelDiskOffset[float64](t)
	replayElementToParallelDiskOffset[float32](t)
}

func replayElementToParallelDiskOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_disk_offset"+suffix[T]()+".tsv", "element_to_parallel_disk_offset", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return ElementToParallelDiskOffset(a[0], a[1], a[2]) }, false)
	t.Logf("element_to_parallel_disk_offset%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 40 && r.errorRows == 15 && r.xRows == wantX, r)
}

func TestElementToParallelAnnulusOffsetReplay(t *testing.T) {
	replayElementToParallelAnnulusOffset[float64](t)
	replayElementToParallelAnnulusOffset[float32](t)
}

func replayElementToParallelAnnulusOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_disk_offset"+suffix[T]()+".tsv", "element_to_parallel_annulus_offset", []string{"a1", "a2", "a3", "a4"}, func(a []T) (T, error) { return ElementToParallelAnnulusOffset(a[0], a[1], a[2], a[3]) }, false)
	t.Logf("element_to_parallel_annulus_offset%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 46 && r.errorRows == 21 && r.xRows == wantX, r)
}

var _ = math.Pi
