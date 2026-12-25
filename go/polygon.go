package viewfactor

import "math"

// Point3 is a corner point or a vector in space, in one length unit.
type Point3[T Float] [3]T

// PolygonOptions holds the settings of PolygonViewFactor. FlatTol is the largest distance of a
// corner from the plane as a fraction of the largest corner distance; RelTol is the target
// absolute error of FAB; MaxDepth is 1 to 48; MaxLeaves is at least 1.
type PolygonOptions[T Float] struct {
	FlatTol, RelTol     T
	MaxDepth, MaxLeaves uint32
}

// DefaultPolygonOptions gives FlatTol 1e-8 and RelTol 1e-10 for float64 (1e-4 and 1e-5 for
// float32), MaxDepth 40 and MaxLeaves 2048.
func DefaultPolygonOptions[T Float]() PolygonOptions[T] {
	if is32[T]() {
		return PolygonOptions[T]{FlatTol: 1e-4, RelTol: 1e-5, MaxDepth: 40, MaxLeaves: 2048}
	}
	return PolygonOptions[T]{FlatTol: 1e-8, RelTol: 1e-10, MaxDepth: 40, MaxLeaves: 2048}
}

// PolygonResult holds the view factors FAB (a to b) and FBA (b to a), the areas of the whole
// polygons (square of the length unit) and the absolute error estimate of FAB.
type PolygonResult[T Float] struct {
	FAB, FBA, AreaA, AreaB, ErrorEstimate T
}

// PolygonWorkLen gives the number of work points that PolygonViewFactor needs: nA + nB + 2.
func PolygonWorkLen(nA, nB int) int { return nA + nB + 2 }

var polyGLX = [4]float64{0.18343464249564978, 0.525532409916329, 0.7966664774136267, 0.9602898564975362}
var polyGLW = [4]float64{0.36268378337836166, 0.3137066458778869, 0.2223810344533745, 0.10122853629037706}

const (
	polyStartParts = 4
	polyMaxDepth   = 48
)

func pSub[T Float](a, b Point3[T]) Point3[T] { return Point3[T]{a[0] - b[0], a[1] - b[1], a[2] - b[2]} }
func pDot[T Float](a, b Point3[T]) T         { return a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
func pNorm[T Float](a Point3[T]) T           { return sqrt(pDot(a, a)) }
func pAxpy[T Float](a Point3[T], s T, b Point3[T]) Point3[T] {
	return Point3[T]{a[0] + s*b[0], a[1] + s*b[1], a[2] + s*b[2]}
}
func pCross[T Float](a, b Point3[T]) Point3[T] {
	return Point3[T]{a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]}
}
func pVtx[T Float](p []Point3[T], i int) Point3[T] { return p[i%len(p)] }

type polyPlane[T Float] struct {
	n, o       Point3[T]
	area, size T
}

func polyAnalyse[T Float](name string, p []Point3[T], flatTol T) (polyPlane[T], error) {
	var pl polyPlane[T]
	if err := require(len(p) >= 3, name, "must have at least 3 corners"); err != nil {
		return pl, err
	}
	o := p[0]
	var nv Point3[T]
	var size T
	for i, q := range p {
		for _, c := range q {
			if err := checkFinite(name, c); err != nil {
				return pl, err
			}
		}
		if d := pNorm(pSub(q, o)); d > size {
			size = d
		}
		c := pCross(pSub(q, o), pSub(pVtx(p, i+1), o))
		nv = Point3[T]{nv[0] + c[0], nv[1] + c[1], nv[2] + c[2]}
	}
	twice := pNorm(nv)
	if err := require(isFinite(twice) && twice > 0, name, "must have an area greater than 0"); err != nil {
		return pl, err
	}
	n := Point3[T]{nv[0] / twice, nv[1] / twice, nv[2] / twice}
	flat := true
	for _, q := range p {
		if abs(pDot(n, pSub(q, o))) > flatTol*size {
			flat = false
		}
	}
	if err := require(flat, name, "must be flat within flat_tol"); err != nil {
		return pl, err
	}
	return polyPlane[T]{n: n, o: o, area: twice * 0.5, size: size}, nil
}

func polyIsConvex[T Float](p []Point3[T], pl polyPlane[T], tol T) bool {
	for i := range p {
		e1 := pSub(pVtx(p, i+1), pVtx(p, i))
		e2 := pSub(pVtx(p, i+2), pVtx(p, i+1))
		if pDot(pCross(e1, e2), pl.n) < -tol*pNorm(e1)*pNorm(e2) {
			return false
		}
	}
	return true
}

func polyDist[T Float](pl polyPlane[T], q Point3[T]) T { return pDot(pl.n, pSub(q, pl.o)) }

func polyDistRange[T Float](pl polyPlane[T], p []Point3[T]) (lo, hi T) {
	lo, hi = T(math.MaxFloat32), -T(math.MaxFloat32)
	if !is32[T]() {
		lo, hi = T(math.MaxFloat64), -T(math.MaxFloat64)
	}
	for _, q := range p {
		d := polyDist(pl, q)
		if d < lo {
			lo = d
		}
		if d > hi {
			hi = d
		}
	}
	return lo, hi
}

// polyClip writes the part of the convex polygon src in front of the plane, minus origin, to out.
func polyClip[T Float](src, out []Point3[T], pl polyPlane[T], eps T, origin Point3[T]) int {
	k := 0
	push := func(v Point3[T]) {
		if k < len(out) {
			out[k] = pSub(v, origin)
			k++
		}
	}
	for i := range src {
		c, nx := pVtx(src, i), pVtx(src, i+1)
		dc, dn := polyDist(pl, c), polyDist(pl, nx)
		inC, inN := dc >= -eps, dn >= -eps
		if inC {
			push(c)
		}
		if inC != inN {
			t := dc / (dc - dn)
			if t < 0 {
				t = 0
			}
			if t > 1 {
				t = 1
			}
			push(pAxpy(c, t, pSub(nx, c)))
		}
	}
	return k
}

func polyGTerm[T Float](x, d T) T {
	s := x*x + d*d
	if s > 0 {
		return x*ln(s) - 2*x + 2*d*atan2(x, d)
	}
	return 0
}

func polyEdgeLog[T Float](p, q, e Point3[T], length T) T {
	w := pSub(p, q)
	u := pDot(w, e)
	d := pNorm(pCross(w, e))
	return (polyGTerm(length-u, d) - polyGTerm(-u, d)) * 0.5
}

func polyGL8[T Float](f func(T) T, lo, hi T) (T, T) {
	mid, hw := (lo+hi)*0.5, (hi-lo)*0.5
	var sum, absSum T
	for i := range polyGLX {
		dx := hw * T(polyGLX[i])
		w := T(polyGLW[i])
		fp, fm := f(mid+dx), f(mid-dx)
		sum += w * (fp + fm)
		absSum += w * (abs(fp) + abs(fm))
	}
	return hw * sum, abs(hw) * absSum
}

type polyCtx[T Float] struct {
	tolPerLen, floor    T
	maxDepth, maxLeaves uint32
}

type polyAcc[T Float] struct {
	total, err T
	leaves     uint32
}

func polyRefine[T Float](f func(T) T, lo, hi, whole T, depth uint32, ctx *polyCtx[T], acc *polyAcc[T]) {
	mid := (lo + hi) * 0.5
	li, la := polyGL8(f, lo, mid)
	ri, ra := polyGL8(f, mid, hi)
	fine := li + ri
	diff := abs(fine - whole)
	tol := ctx.tolPerLen * (hi - lo)
	floor := ctx.floor * (la + ra)
	bound := floor
	if tol > floor {
		bound = tol
	}
	if diff <= bound || depth >= ctx.maxDepth || acc.leaves >= ctx.maxLeaves {
		acc.total += fine
		acc.err += diff
		acc.leaves++
		return
	}
	polyRefine(f, lo, mid, li, depth+1, ctx, acc)
	polyRefine(f, mid, hi, ri, depth+1, ctx, acc)
}

func polyContour[T Float](pa, pb []Point3[T], tolTotal T, o PolygonOptions[T]) (T, T) {
	var perimeter T
	for i := range pa {
		perimeter += pNorm(pSub(pVtx(pa, i+1), pVtx(pa, i)))
	}
	ctx := &polyCtx[T]{tolPerLen: tolTotal / perimeter, floor: 32 * T(epsilon[T]()), maxDepth: o.MaxDepth, maxLeaves: o.MaxLeaves}
	var total, errSum T
	for i := range pa {
		q0 := pa[i]
		dv := pSub(pVtx(pa, i+1), q0)
		length := pNorm(dv)
		if length <= 0 {
			continue
		}
		e := Point3[T]{dv[0] / length, dv[1] / length, dv[2] / length}
		f := func(s T) T {
			p := pAxpy(q0, s, e)
			var sum T
			for j := range pb {
				r0 := pb[j]
				rv := pSub(pVtx(pb, j+1), r0)
				rl := pNorm(rv)
				if rl > 0 {
					ej := Point3[T]{rv[0] / rl, rv[1] / rl, rv[2] / rl}
					sum += pDot(e, ej) * polyEdgeLog(p, r0, ej, rl)
				}
			}
			return sum
		}
		acc := &polyAcc[T]{}
		step := length / polyStartParts
		for k := 0; k < polyStartParts; k++ {
			lo := step * T(k)
			hi := length
			if k+1 != polyStartParts {
				hi = step * T(k+1)
			}
			whole, _ := polyGL8(f, lo, hi)
			polyRefine(f, lo, hi, whole, 0, ctx, acc)
		}
		total += acc.total
		errSum += acc.err
	}
	return total, errSum
}

func polyCheckOptions[T Float](o PolygonOptions[T]) error {
	if err := firstInputError(checkFinite("options", o.FlatTol), checkFinite("options", o.RelTol)); err != nil {
		return err
	}
	if err := require(o.FlatTol > 0, "options", "flat_tol must be greater than 0"); err != nil {
		return err
	}
	if err := require(o.RelTol > 0, "options", "rel_tol must be greater than 0"); err != nil {
		return err
	}
	if err := require(o.MaxDepth >= 1 && o.MaxDepth <= polyMaxDepth, "options", "max_depth must be 1 to 48"); err != nil {
		return err
	}
	return require(o.MaxLeaves >= 1, "options", "max_leaves must be at least 1")
}

// PolygonViewFactor gives the view factor between two flat polygons a and b in any position, by
// contour integration (Stokes' theorem). a and b are corner points in order; the front side is the
// side from which the corners run counterclockwise. work holds at least PolygonWorkLen(len(a),
// len(b)) points. Lengths share one unit; areas are in its square. A polygon that crosses the plane
// of the other is cut at the plane first (convex only). Polygons that face away give 0. Nothing
// between the polygons is taken into account.
//
// InvalidInputError names "a" or "b" (fewer than 3 corners, nonfinite, no area, not flat, or
// non-convex and crossing the plane of the other), "work" (too short) or "options". NoValueError
// means the sum is not finite.
func PolygonViewFactor[T Float](a, b, work []Point3[T], options PolygonOptions[T]) (PolygonResult[T], error) {
	var zero PolygonResult[T]
	if err := polyCheckOptions(options); err != nil {
		return zero, err
	}
	pa, err := polyAnalyse("a", a, options.FlatTol)
	if err != nil {
		return zero, err
	}
	pb, err := polyAnalyse("b", b, options.FlatTol)
	if err != nil {
		return zero, err
	}
	if err := require(len(work) >= PolygonWorkLen(len(a), len(b)), "work", "must hold at least a.len() + b.len() + 2 points"); err != nil {
		return zero, err
	}
	size := pb.size
	if pa.size > pb.size {
		size = pa.size
	}
	eps := options.FlatTol * size
	bLo, bHi := polyDistRange(pa, b)
	aLo, aHi := polyDistRange(pb, a)
	none := PolygonResult[T]{AreaA: pa.area, AreaB: pb.area}
	if bHi <= eps || aHi <= eps {
		return none, nil
	}
	if bLo < -eps {
		if err := require(polyIsConvex(b, pb, options.FlatTol), "b", "crosses the plane of a and is not convex"); err != nil {
			return zero, err
		}
	}
	if aLo < -eps {
		if err := require(polyIsConvex(a, pa, options.FlatTol), "a", "crosses the plane of b and is not convex"); err != nil {
			return zero, err
		}
	}
	wa, wb := work[:len(a)+1], work[len(a)+1:]
	ka := polyClip(a, wa, pb, eps, pa.o)
	kb := polyClip(b, wb, pa, eps, pa.o)
	if ka < 3 || kb < 3 {
		return none, nil
	}
	twoPiA := T(2*math.Pi) * pa.area
	sum, errSum := polyContour(wa[:ka], wb[:kb], options.RelTol*twoPiA, options)
	fab := sum / twoPiA
	fba := fab * pa.area / pb.area
	if !isFinite(fab) || !isFinite(fba) {
		return zero, &NoValueError{Reason: "the contour sum is not finite"}
	}
	return PolygonResult[T]{FAB: fab, FBA: fba, AreaA: pa.area, AreaB: pb.area, ErrorEstimate: errSum / twoPiA}, nil
}
