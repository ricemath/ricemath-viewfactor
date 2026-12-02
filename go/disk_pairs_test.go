package viewfactor

import (
	"math"
	"testing"
)

func TestCoaxialDisksReplay(t *testing.T) {
	replayCoaxialDisks[float64](t)
	replayCoaxialDisks[float32](t)
}

func replayCoaxialDisks[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "coaxial_disks", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return CoaxialDisks(a[0], a[1], a[2]) }, false)
	t.Logf("coaxial_disks%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 44 && r.errorRows == 12 && r.xRows == wantX, r)
}

func TestDiskToCoaxialAnnulusReplay(t *testing.T) {
	replayDiskToCoaxialAnnulus[float64](t)
	replayDiskToCoaxialAnnulus[float32](t)
}

func replayDiskToCoaxialAnnulus[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "disk_to_coaxial_annulus", []string{"a1", "a2", "a3", "a4"}, func(a []T) (T, error) { return DiskToCoaxialAnnulus(a[0], a[1], a[2], a[3]) }, false)
	t.Logf("disk_to_coaxial_annulus%s: %+v", suffix[T](), r)
	wantX := 0
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 39 && r.errorRows == 17 && r.xRows == wantX, r)
}

func TestAnnulusToCoaxialDiskReplay(t *testing.T) {
	replayAnnulusToCoaxialDisk[float64](t)
	replayAnnulusToCoaxialDisk[float32](t)
}

func replayAnnulusToCoaxialDisk[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/annulus_pairs"+suffix[T]()+".tsv", "annulus_to_coaxial_disk", []string{"a1", "a2", "a3", "a4"}, func(a []T) (T, error) { return AnnulusToCoaxialDisk(a[0], a[1], a[2], a[3]) }, false)
	t.Logf("annulus_to_coaxial_disk%s: %+v", suffix[T](), r)
	wantX := 4
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 12 && r.errorRows == 4 && r.xRows == wantX, r)
}

func TestAnnulusToCoaxialAnnulusReplay(t *testing.T) {
	replayAnnulusToCoaxialAnnulus[float64](t)
	replayAnnulusToCoaxialAnnulus[float32](t)
}

func replayAnnulusToCoaxialAnnulus[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/annulus_pairs"+suffix[T]()+".tsv", "annulus_to_coaxial_annulus", []string{"a1", "a2", "a3", "a4", "a5"}, func(a []T) (T, error) { return AnnulusToCoaxialAnnulus(a[0], a[1], a[2], a[3], a[4]) }, false)
	t.Logf("annulus_to_coaxial_annulus%s: %+v", suffix[T](), r)
	wantX := 4
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 12 && r.errorRows == 4 && r.xRows == wantX, r)
}

var _ = math.Pi
