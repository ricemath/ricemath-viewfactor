# Methods of the functions of `polygon`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/polygon.rs`.

## polygon_work_len

`pub const fn polygon_work_len(n_a: usize, n_b: usize) -> usize`
Kind: definition. No outside source: a definition or a derivation in this section.

The length of the work memory that [`polygon_view_factor`] needs for polygons with `n_a` and
`n_b` corners: `n_a + n_b + 2` points.

## polygon_view_factor

`pub fn polygon_view_factor<T: Float>( a: &[[T; 3]], b: &[[T; 3]], work: &mut [[T; 3]], options: &PolygonOptions<T>, ) -> Result<PolygonResult<T>, Error>`
Kind: derived. No outside source: a definition or a derivation in this section. Note: The spec says read: via and names the request text for this function; that text is not a publication, so it is a work here with read none.

The view factor between two flat polygons `a` and `b` in any position.

`a` and `b` are lists of corner points `[x, y, z]` in order; the front side of a polygon is
the side from which its corners run counterclockwise. `work` is the work memory (no
allocation happens here): at least [`polygon_work_len`]`(a.len(), b.len())` points. `options`
are the tolerances, see [`PolygonOptions`].

The result has `F_ab`, `F_ba = F_ab A_a / A_b`, both areas and the error estimate. A polygon
that crosses the plane of the other is cut at the plane first (convex polygons only). Polygons
that face away from each other, or lie in one plane, give 0. Nothing between the two polygons
is taken into account. Lengths in one unit; areas in its square; angles do not occur.

Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Stokes'
theorem applied twice gives A1 F12 = (1 / (2 pi)) double contour integral of ln(r) dr1.dr2
over the edges of both polygons. For two edges the inner integral along one edge is
elementary; the outer integral is done by quadrature in the code. Edges on a common line are a
special case, taken as the limit. Parts of a polygon below the horizon of the other are
clipped away first, so that only visible parts contribute.

### Errors

[`Error::InvalidInput`] with the name `"a"` or `"b"` for fewer than 3 corners, a coordinate
that is not finite, an area that is not above 0, a polygon that is not flat, or a non-convex
polygon that crosses the plane of the other; `"work"` for a work memory that is too short;
`"options"` for `flat_tol` or `rel_tol` that is not finite and above 0, a `max_depth` outside
1 to 48, or `max_leaves` of 0. [`Error::NoValue`] when the sum is not finite.
