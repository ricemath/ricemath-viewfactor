# Uncertainty scope

A caller who uses plain f32 or f64 keeps the existing signatures and result bits.
This page inventories the functions that take uncertain numbers. The Rust, Go, Ada, Java,
JavaScript, Perl, MATLAB, Python and R functions that have a `_propagate` C form
accept them;
see the sections Uncertain numbers of docs/pages/functions.md. Plain calls do not change.
In Ada every in-scope function has an uncertain form (a `Measured` for each input); the
coverage test `tests/ada_uncertainty_coverage.rs` in the gate keeps it so.

All real scalar geometry and exchange functions are in scope, including closed forms
that are mathematically exact. Exact here does not mean integer-valued. Mixed count
and real inputs are in scope for their real inputs; counts remain fixed. Arrays,
slices, batch operations and primitive helpers are outside this first scope.

Regenerate this page: `python3 -I tools/oracle/gen_uncertainty_scope.py --write`.
Read from src/; no external catalogue, paper or library implementation was used.

## Public functions

Names include the defining module. Root re-exports refer to the same function.
Float methods are included as helpers. There are no callbacks or integer-only
mathematical free functions in this version.

| Function | Decision | Input limits and units | Seams |
|---|---|---|---|
| `batch::batch_kernel` | not in scope: batch/SIMD helper | see batch input slices | batch dispatch |
| `batch::force_scalar_kernel` | not in scope: batch/SIMD helper | see batch input slices | batch dispatch |
| `batch::concentric_spheres_batch` | not in scope: batch arrays | see batch input slices | batch dispatch |
| `batch::reciprocity_batch` | not in scope: batch arrays | see batch input slices | batch dispatch |
| `batch::two_surface_exchange_batch` | not in scope: batch arrays | see batch input slices | batch dispatch |
| `cones::cone_lateral_to_base` | in scope | half_angle finite in (0, pi/2), radians; dimensionless factor | none in the interior; domain/error boundaries below |
| `cones::cone_lateral_to_lateral` | in scope | half_angle finite in (0, pi/2), radians; dimensionless factor | none in the interior; domain/error boundaries below |
| `cones::frustum_end_to_lateral` | in scope | all radii and h finite and > 0, in one length unit; dimensionless factor | none in the interior; domain/error boundaries below |
| `cones::frustum_lateral_to_end` | in scope | all radii and h finite and > 0, in one length unit; dimensionless factor | none in the interior; domain/error boundaries below |
| `cones::frustum_lateral_to_lateral` | in scope | all radii and h finite and > 0, in one length unit; dimensionless factor | none in the interior; domain/error boundaries below |
| `cylinder_enclosure::cylinder_end_to_end` | in scope | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `cylinder_enclosure::cylinder_end_to_side` | in scope | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `cylinder_enclosure::cylinder_side_to_end` | in scope | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `cylinder_enclosure::cylinder_side_to_self` | in scope | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `cylinder_enclosure::coaxial_cylinders_outer_to_inner` | in scope | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below; f32/f64 type dispatch, fixed for a call; C1: atan2 b=0 is continuous |
| `cylinder_enclosure::coaxial_cylinders_inner_to_outer` | in scope | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below; f32/f64 type dispatch, fixed for a call; C1: atan2 b=0 is continuous |
| `cylinder_enclosure::coaxial_cylinders_outer_to_self` | in scope | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below; f32/f64 type dispatch, fixed for a call; C1: atan2 b=0 is continuous |
| `cylinder_enclosure::coaxial_cylinders_outer_to_end` | in scope | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below; f32/f64 type dispatch, fixed for a call; C1: atan2 b=0 is continuous |
| `disk_pairs::coaxial_disks` | in scope | `r1`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `disk_pairs::disk_to_coaxial_annulus` | in scope | `r1`, `h` finite and > 0, finite `0 <= r_inner < r_outer`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | D1: r_inner=0 omitted disk, domain boundary |
| `disk_pairs::annulus_to_coaxial_disk` | in scope | finite `0 <= r_inner < r_outer`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | D2: r_inner=0 omitted source, domain boundary |
| `disk_pairs::annulus_to_coaxial_annulus` | in scope | finite `0 <= r1_inner < r1_outer`, `0 <= r2_inner < r2_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | D1/D2: either inner radius=0, domain boundaries |
| `element_views::element_to_parallel_rectangle` | in scope | `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `element_views::element_to_perpendicular_rectangle` | in scope | `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `element_views::element_to_coaxial_disk` | in scope | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `element_views::element_to_sphere` | in scope | `r`, `d` finite and > 0, `d > r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `element_views::element_to_parallel_rectangle_offset` | in scope | finite `x0 < x1`, `y0 < y1` (any sign), `c > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | E1: each corner x=0 or y=0 uses zero; otherwise signed absolute coordinates |
| `element_views::element_to_perpendicular_rectangle_offset` | in scope | finite `d > 0`, `y0 < y1` (any sign), `0 <= z0 < z1`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | E2: y corner=0; z0=0 is a domain boundary |
| `element_views::element_to_parallel_disk_offset` | in scope | finite `r > 0`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | E3: max(r,h,e) ties; E4: h=e; E5: h*h+e*e-r*r=0 |
| `element_views::element_to_parallel_annulus_offset` | in scope | finite `0 < r_inner < r_outer`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | E3: max(r_outer,h,e) ties; E4: h=e; E6/E7: ai=0 or ao=0 selects straddling branch |
| `float::from_f64` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::to_f64` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::abs` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::sqrt` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::hypot` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::atan` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::atan2` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::asin` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::sin` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::cos` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::exp_m1` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::ln` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::ln_1p` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::is_nan` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `float::is_finite` | not in scope: primitive/conversion helper | primitive Float domain | helper |
| `offset_rectangles::parallel_rectangles_offset` | in scope | finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `z` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `offset_rectangles::perpendicular_rectangles_offset` | in scope | finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `x0 >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | O1: max ties; O2: corner r=0 or q=0 |
| `rectangle_pairs::parallel_rectangles` | in scope | `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | P1: a/c or b/c = 1/4; d_term z=0 is an asymptotic boundary |
| `rectangle_pairs::perpendicular_rectangles` | in scope | `w`, `h`, `l` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | P2: min(w/l,h/l)=1; P3: log argument=-1/2; P4: w=h ordering |
| `relations::reciprocity` | in scope | `f12` finite in `[0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless view factor. | R1: r=f12*a1/a2=1 clamp; R2: r=1+2*eps error boundary; f12=0 boundary |
| `relations::summation_remainder` | not in scope: array or slice input | see source contract | array API |
| `relations::two_surface_exchange` | in scope | `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor. Requires f12*a1/a2 <= 1. | R2: f12*a1/a2=1 is an error boundary; no numeric branch inside |
| `relations::reradiating_exchange` | in scope | `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor. Requires f12*a1/a2 <= 1. | R3: f12=1 or f12*a1/a2=1, missing indirect path (domain boundary) |
| `relations::shielded_plates_exchange` | in scope | `e1`, `e2`, `e_shield` in `(0, 1]` (dimensionless); `shields` is a count. The result is a dimensionless exchange factor. | R4: shields=0 versus positive count; discrete parameter |
| `relations::gray_enclosure_heat_flows` | not in scope: array or slice input | see source contract | array API |
| `sphere_views::sphere_to_coaxial_disk` | in scope | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `sphere_views::sphere_to_rectangle_corner` | in scope | `a`, `b`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `sphere_views::concentric_spheres` | in scope | `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `sphere_views::sphere_to_parallel_rectangle_offset` | in scope | finite `x0 < x1`, `y0 < y1`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `sphere_views::sphere_to_coaxial_annulus` | in scope | finite `0 <= r_inner < r_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | S1: h=r_outer scale tie |
| `sphere_views::sphere_to_triangle` | not in scope: array or slice input | see source contract | array API |
| `strips_2d::crossed_strings` | in scope | `crossed`, `uncrossed`, `w1` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `strips_2d::parallel_strips` | in scope | `w`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `strips_2d::strips_common_edge` | in scope | `w1`, `w2` finite and > 0 in one length unit; `angle` in radians, strictly between 0 and pi. The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `strips_2d::parallel_strips_offset` | in scope | `w1`, `w2`, `h` finite and > 0, `s` finite (any sign); lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `tubes_2d::parallel_cylinders` | in scope | `r`, `d` finite and > 0, `d >= 2 r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `tubes_2d::concentric_cylinders` | in scope | `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `tubes_2d::plane_to_tube_row` | in scope | `d`, `s` finite and > 0, `s >= d`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `tubes_2d::strip_to_cylinder` | in scope | `r`, `c` finite and > 0, `c > r`, finite `b1 < b2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `tubes_2d::parallel_cylinders_unequal` | in scope | `r1`, `r2`, `d` finite and > 0, `d >= r1 + r2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. | none in the interior; domain/error boundaries below |
| `uncertain::new` | not in scope: uncertainty type, not a view factor | the type itself | helper |
| `uncertain::exact` | not in scope: uncertainty type, not a view factor | the type itself | helper |
| `uncertain::value` | not in scope: uncertainty type, not a view factor | the type itself | helper |
| `uncertain::std_dev` | not in scope: uncertainty type, not a view factor | the type itself | helper |
| `polygon::polygon_view_factor` | not in scope: 3 (n_a + n_b) coordinates and no closed-form derivative | see docs/expansion/polygon-contour-integral.md | no first-order rule yet |
| `polygon::polygon_work_len` | not in scope: size helper, not a view factor | the work length | helper |

## Seam values and slopes

All lengths below use one arbitrary unit; factors are dimensionless. A typical caller
standard deviation (std_dev) of the returned factor is **0.001**. The classification
threshold is 1% of that, **0.00001**. A finite step at or below that threshold is
called a **corner** here, including smooth joins; a larger step is a **jump**.
This convention does not assert a derivative discontinuity at a smooth join.
A caller with a much smaller std_dev must compare the step to its own threshold.

The table uses mpmath at 50 decimal digits. Values are the signed right-minus-left
step at the same point, not a finite-width difference. Slopes use a symmetric
secant of each analytic continuation with delta=1e-15 (printed to 12 digits).
This avoids differentiating a branch predicate. O2 has a logarithmic second
derivative; its displayed first slopes tend to zero. Values below 1e-45 are printed
as 0. P1 retains the source's finite 24-term series, rather than replacing it
with the infinite series. Other equivalent expressions agree to working precision.

| Seam | Point and varying input | Value step | Left slope | Right slope | Result |
|---|---|---:|---:|---:|---|
| P1 | a=1/4,b=c=1; vary a | 2.32214073619e-33 | 0.236567126477 | 0.236567126477 | corner |
| P2 | w=l=1,h=2; vary w | 0 | -0.124017143491 | -0.124017143491 | corner |
| P3 | w=1/2,h=sqrt(5/12),l=1; vary w | 0 | -0.277843001672 | -0.277843001672 | corner |
| P4 | w=h=2,l=1; vary w | 0 | -0.0558718252936 | -0.0558718252936 | corner |
| R1 | a1=2,a2=1; vary f12 through 1/2 (computed r=1) | 0 | 2.0 | 0 | corner |
| E1 | lower x/y corner=0, other endpoints=1; vary lower corner | 0 | -0.204577471546 | -0.204577471546 | corner |
| E2 | lower x/y corner=0, other endpoints=1; vary lower corner | 0 | -0.0795774715459 | -0.0795774715459 | corner |
| E3 | r=h=1,e=1/2; vary r across max tie | 0 | 0.549569285564 | 0.549569285564 | corner |
| C1 outer_to_inner | ri=1,ro=2,l=sqrt(3); vary l | 0 | 0.0833333333333 | 0.0833333333333 | corner |
| C1 inner_to_outer | ri=1,ro=2,l=sqrt(3); vary l | 0 | 0.166666666667 | 0.166666666667 | corner |
| C1 outer_to_self | ri=1,ro=2,l=sqrt(3); vary l | 0 | 0.0815886049343 | 0.0815886049343 | corner |
| C1 outer_to_end | ri=1,ro=2,l=sqrt(3); vary l | 0 | -0.0824609691338 | -0.0824609691338 | corner |
| D1 | r1=h=1,ro=2,ri=0; radius continuation | 0 | 0 | 0 | corner |
| D2 | ro=2,r2=h=1,ri=0; radius continuation | 0 | 0 | 0 | corner |
| E4 | r=1/2,h=e=1; vary h | 0 | -0.0152658134879 | -0.0152658134879 | corner |
| E5 | r=sqrt(2),h=e=1; vary r | 0 | 0.5 | 0.5 | corner |
| E6 | ri=sqrt(2),ro=2,h=e=1; vary ri | 0 | -0.5 | -0.5 | corner |
| E7 | ri=1,ro=sqrt(2),h=e=1; vary ro | 0 | 0.5 | 0.5 | corner |
| S1 | ri=1/2,ro=h=1; vary h | 0 | -0.0873339761966 | -0.0873339761966 | corner |
| O2 | corner x=z=0; vary d through zero | 0 | 0 | 0 | corner |

## Boundaries and shared seams

- C1 probes each full finite coaxial-cylinder result at b=0. D1/D2 show
  analytic radius continuations only; negative radii remain outside the API domain.
- R1's right slope is the clamp continuation, valid only within 2*eps above 1.
  Its width is 4.440892098500626e-16 for f64 and 2.384185791015625e-7 for f32.
  At f12=0 only the nonnegative side is valid, with value 0 and slope a1/a2.
- R2 is a transition to an error, not a number: the value step and the slope on
  the error side are undefined. The two exchange functions reject r>1 immediately;
  reciprocity rejects r>1+2*eps. This is a domain boundary, not a numeric jump.
- R3 has only one valid side at f12=1 or r=1. The indirect path tends to zero;
  there is no finite value jump. At a1=a2=1,e1=e2=1,f12=1 the limiting value is 1,
  inward slope is 1/2, and the other side is an error (slope undefined).
- R4 is discrete, so derivatives with respect to shields do not exist. For black
  plates and shields, count 0 gives 1 and count 1 gives 1/2: a step of -1/2, a jump
  under the typical std_dev rule. No derivative is assigned to this integer input.
- D1/D2 omit a zero-radius term. The subtracted term vanishes quadratically:
  the one-sided radius slope is 0 and step is 0 (corner); negative radius is invalid.
  This applies separately to either inner radius of an annulus pair.
- E1 has symmetric x/y zero crossings. E2's lateral coordinate crosses zero;
  its height coordinate may only approach zero from above, with slope 0 and no step.
- E3 and O1 are changes in the positive scale used to normalize a homogeneous
  formula. Every max tie has step 0 and identical slopes in exact arithmetic
  (corner), including a three-way tie. E3 gives a representative full-value probe;
  annulus scaling uses the same invariance. E4 changes only the factorization of a.
- E6/E7 apply separately at each annulus radius. E4 applies at both radii.
- O2 also has r=0,d!=0: the angular term tends to 0 quadratically and the radial
  first slope is 0; step 0 (corner). At q=0 the shown continuation has value 0
  and limiting slope 0. Only nonnegative radial coordinates are valid. O1's
  candidates are r1.x1,r2.x1, both y widths, and the two cross-endpoint distances.
- The finite coaxial-cylinder atan2 denominators cross b=l²-(r_outer²-r_inner²)=0
  with positive numerators: no branch-cut jump, equal slopes on both sides.
  f32 promotion is a type choice, not an input seam. There are no lookup tables.
- All other strict positivity/order/angle checks are domain boundaries, with an
  error on at least one side; no two numeric slopes or corner/jump classification
  exist across an error. Touching cylinders d=r1+r2 and touching tubes s=d are
  such boundaries, as are cone angles 0 and pi/2 and strip angles 0 and pi.
- Every function can fail on nonfinite intermediates at extreme finite ratios.
  Overflow, underflow, rounding and libm approximations are float effects, not
  additional real-formula regimes. Limits in the table do not promise that every
  finite valid geometry has representable intermediates. The API returns NoValue
  for a nonfinite result. Underflow can also produce a finite zero. The P1 z=0
  continuation atan(z)/z=1 is smooth with zero first slope; z tends to zero in
  the exact geometry only at an excluded zero ratio or asymptotic limit.

## Release notes

Added an inventory for planning uncertainty support; plain calls stay unchanged.
