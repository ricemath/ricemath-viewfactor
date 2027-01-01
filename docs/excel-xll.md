# Excel XLL

## Install

The native XLL supports **64-bit Excel for Windows desktop only**. It is not
signed and is not published. The add-in is never code-signed. It calls the Rust core through the C static library;
all worksheet calculations use double precision. Real Excel installation and
host checks are steps that you do by hand on your computer.

Do these steps by hand on your computer, on Windows with 64-bit Excel:

1. Copy `ricemath_viewfactor.xll` to a trusted folder that you control.
2. For a downloaded file, right-click the copied XLL, select **Properties**,
   tick **Unblock** on the General tab, then select **Apply** and **OK**.
   If Unblock is absent, the file has no download block to remove.
3. In Excel, select **File > Options > Add-ins**. In Manage, select
   **Excel Add-ins**, select **Go**, then **Browse** and choose the XLL.
   Keep its checkbox selected in the add-ins list.
4. Enter one of the example formulas below. Load only this XLL or the Office.js
   add-in because their function names are identical.

Windows SmartScreen or Excel may warn about an unsigned add-in. Verify the
file's origin before loading it. Organization policy can prevent loading even
after Unblock; follow that policy. Unblock does not sign the
file. The Wine test program does not prove installation in a real Excel host.

## Which route

The [Office.js add-in](excel.md) serves Excel on the web, Mac, and Windows where
Office.js custom functions are available. It needs its hosted web runtime.
The XLL runs in Windows desktop Excel without a web server. Native calls avoid
the web runtime boundary and can be faster on large sheets; no comparative
benchmark is claimed here. Both routes use the same `VIEWFACTOR.<ID>` names.
Load only one route in an Excel session to avoid duplicate registrations.

## Functions

`polygon_view_factor` is not offered in the XLL. A worksheet call does not pass lists of corner points with tolerances. Use the C library or Python for it.

Enter formulas as `=VIEWFACTOR.<ID>(...)`. The table lists all 45 registered
functions, their arguments in order, and their C entry points. These entry points
have the `rm_viewfactor_` prefix; the XLL exports use `xll_` with the same suffix.
See the [C API](c-api.md) for C output and error-detail arguments.

L denotes one consistent length unit per call, and L² its square. Angles use
radians. View factors, exchange factors, and emissivities are dimensionless.
For 2D reciprocity, areas are emitting segment lengths in L. All numeric inputs
must be finite. Ranges contain numeric cells and are flattened row by row.
Sphere-to-plane calls omit the sphere radius; the sphere must clear the plane.

| Excel name | Arguments, units and ranges | C function |
| --- | --- | --- |
| `VIEWFACTOR.VERSION` | `=VIEWFACTOR.VERSION()` takes no arguments and returns the native C library version text. |
| `VIEWFACTOR.CYLINDER_END_TO_END` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `rm_viewfactor_cylinder_end_to_end` |
| `VIEWFACTOR.CYLINDER_END_TO_SIDE` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `rm_viewfactor_cylinder_end_to_side` |
| `VIEWFACTOR.CYLINDER_SIDE_TO_END` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `rm_viewfactor_cylinder_side_to_end` |
| `VIEWFACTOR.CYLINDER_SIDE_TO_SELF` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `rm_viewfactor_cylinder_side_to_self` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `rm_viewfactor_coaxial_cylinders_outer_to_inner` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `rm_viewfactor_coaxial_cylinders_inner_to_outer` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `rm_viewfactor_coaxial_cylinders_outer_to_self` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `rm_viewfactor_coaxial_cylinders_outer_to_end` |
| `VIEWFACTOR.COAXIAL_DISKS` | `r1`: Source radius in L; finite and positive.<br>`r2`: Target radius in L; finite and positive.<br>`h`: Plane separation in L; finite and positive. | `rm_viewfactor_coaxial_disks` |
| `VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS` | `r1`: Source radius in L; finite and positive.<br>`r_inner`: Inner radius in L; finite and nonnegative.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`h`: Plane separation in L; finite and positive. | `rm_viewfactor_disk_to_coaxial_annulus` |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK` | `r_inner`: Inner radius in L; finite and nonnegative.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`r2`: Target radius in L; finite and positive.<br>`h`: Plane separation in L; finite and positive. | `rm_viewfactor_annulus_to_coaxial_disk` |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS` | `r1_inner`: Source inner radius in L; finite and nonnegative.<br>`r1_outer`: Source outer radius in L; finite and greater than r1_inner.<br>`r2_inner`: Target inner radius in L; finite and nonnegative.<br>`r2_outer`: Target outer radius in L; finite and greater than r2_inner.<br>`h`: Plane separation in L; finite and positive. | `rm_viewfactor_annulus_to_coaxial_annulus` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE` | `a`: Target width in L; finite and positive.<br>`b`: Target height in L; finite and positive.<br>`c`: Plane distance in L; finite and positive. | `rm_viewfactor_element_to_parallel_rectangle` |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE` | `a`: Target width in L; finite and positive.<br>`b`: Target height in L; finite and positive.<br>`c`: Plane distance in L; finite and positive. | `rm_viewfactor_element_to_perpendicular_rectangle` |
| `VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK` | `r`: Disk radius in L; finite and positive.<br>`h`: Normal distance in L; finite and positive. | `rm_viewfactor_element_to_coaxial_disk` |
| `VIEWFACTOR.ELEMENT_TO_SPHERE` | `r`: Sphere radius in L; finite and positive.<br>`d`: Center distance in L; finite and greater than r. | `rm_viewfactor_element_to_sphere` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET` | `x0`: Lower x bound in L; finite.<br>`x1`: Upper x bound, greater than x0 in L; finite.<br>`y0`: Lower y bound in L; finite.<br>`y1`: Upper y bound, greater than y0 in L; finite.<br>`c`: Plane height in L; finite and positive. | `rm_viewfactor_element_to_parallel_rectangle_offset` |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET` | `d`: Plane distance in L; finite and positive.<br>`y0`: Lower y bound in L; finite.<br>`y1`: Upper y bound, greater than y0 in L; finite.<br>`z0`: Lower z bound in L; finite and nonnegative.<br>`z1`: Upper z bound, greater than z0 in L; finite. | `rm_viewfactor_element_to_perpendicular_rectangle_offset` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET` | `r`: Disk radius in L; finite and positive.<br>`h`: Plane height in L; finite and positive.<br>`e`: Axis offset in L; finite and nonnegative. | `rm_viewfactor_element_to_parallel_disk_offset` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`h`: Plane height in L; finite and positive.<br>`e`: Axis offset in L; finite and nonnegative. | `rm_viewfactor_element_to_parallel_annulus_offset` |
| `VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET` | `r1`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1.<br>`r2`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1.<br>`z`: Plane separation in L; finite and positive. | `rm_viewfactor_parallel_rectangles_offset` |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET` | `r1`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1. x0>=0; r2 x denotes z.<br>`r2`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1. x0>=0; r2 x denotes z. | `rm_viewfactor_perpendicular_rectangles_offset` |
| `VIEWFACTOR.PARALLEL_RECTANGLES` | `a`: Width in L; finite and positive.<br>`b`: Height in L; finite and positive.<br>`c`: Plane separation in L; finite and positive. | `rm_viewfactor_parallel_rectangles` |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES` | `w`: Source width in L; finite and positive.<br>`h`: Target height in L; finite and positive.<br>`l`: Common edge length in L; finite and positive. | `rm_viewfactor_perpendicular_rectangles` |
| `VIEWFACTOR.RECIPROCITY` | `f12`: Dimensionless forward factor; finite in [0,1].<br>`a1`: Source area in L² (length for 2D); finite and positive.<br>`a2`: Target area in L²; finite and positive. | `rm_viewfactor_reciprocity` |
| `VIEWFACTOR.SUMMATION_REMAINDER` | `known`: Dimensionless factors read row by row; finite in [0,1], sum at most 1. | `rm_viewfactor_summation_remainder` |
| `VIEWFACTOR.TWO_SURFACE_EXCHANGE` | `e1`: Dimensionless emissivity; finite in (0,1].<br>`e2`: Dimensionless emissivity; finite in (0,1].<br>`a1`: Area in L²; finite and positive.<br>`a2`: Area in L²; finite and positive.<br>`f12`: Dimensionless factor; finite in (0,1], f12*a1/a2<=1. | `rm_viewfactor_two_surface_exchange` |
| `VIEWFACTOR.RERADIATING_EXCHANGE` | `e1`: Dimensionless emissivity; finite in (0,1].<br>`e2`: Dimensionless emissivity; finite in (0,1].<br>`a1`: Area in L²; finite and positive.<br>`a2`: Area in L²; finite and positive.<br>`f12`: Dimensionless factor; finite in (0,1], f12*a1/a2<=1. | `rm_viewfactor_reradiating_exchange` |
| `VIEWFACTOR.SHIELDED_PLATES_EXCHANGE` | `e1`: Dimensionless emissivity; finite in (0,1].<br>`e2`: Dimensionless emissivity; finite in (0,1].<br>`e_shield`: Dimensionless shield emissivity; finite in (0,1], even for zero shields.<br>`shields`: Dimensionless count; finite whole number in [0,65535] (wrapper limit). | `rm_viewfactor_shielded_plates_exchange` |
| `VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS` | `n`: Whole surface count in [1,16384].<br>`f`: n² dimensionless view factors, row by row.<br>`area`: n positive areas in L².<br>`emissivity`: n dimensionless values in (0,1].<br>`eb`: n nonnegative emissive powers per L².<br>`work`: n*(n+1) numeric scratch entries.<br>`q`: n numeric output scratch entries. | `rm_viewfactor_gray_enclosure_heat_flows` |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_DISK` | `r`: Disk radius in L; finite and positive.<br>`h`: Center-to-plane distance in L; finite and positive. | `rm_viewfactor_sphere_to_coaxial_disk` |
| `VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER` | `a`: Rectangle width in L; finite and positive.<br>`b`: Rectangle height in L; finite and positive.<br>`h`: Center-to-plane distance in L; finite and positive. | `rm_viewfactor_sphere_to_rectangle_corner` |
| `VIEWFACTOR.CONCENTRIC_SPHERES` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner. | `rm_viewfactor_concentric_spheres` |
| `VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET` | `x0`: Lower x bound in L; finite.<br>`x1`: Upper x bound in L; finite and greater than x0.<br>`y0`: Lower y bound in L; finite.<br>`y1`: Upper y bound in L; finite and greater than y0.<br>`h`: Center-to-plane distance in L; finite and positive. | `rm_viewfactor_sphere_to_parallel_rectangle_offset` |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS` | `r_inner`: Inner radius in L; finite and nonnegative.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`h`: Center-to-plane distance in L; finite and positive. | `rm_viewfactor_sphere_to_coaxial_annulus` |
| `VIEWFACTOR.SPHERE_TO_TRIANGLE` | `p0`: Three finite coordinates in L read row by row; nondegenerate plane clear of origin.<br>`p1`: Three finite coordinates in L read row by row; nondegenerate plane clear of origin.<br>`p2`: Three finite coordinates in L read row by row; nondegenerate plane clear of origin. | `rm_viewfactor_sphere_to_triangle` |
| `VIEWFACTOR.CROSSED_STRINGS` | `crossed`: Crossed string length sum in L; finite and positive.<br>`uncrossed`: Uncrossed string length sum in L; finite and positive.<br>`w1`: Source width in L; finite and positive. | `rm_viewfactor_crossed_strings` |
| `VIEWFACTOR.PARALLEL_STRIPS` | `w`: Width in L; finite and positive.<br>`h`: Perpendicular gap in L; finite and positive. | `rm_viewfactor_parallel_strips` |
| `VIEWFACTOR.STRIPS_COMMON_EDGE` | `w1`: Source width in L; finite and positive.<br>`w2`: Target width in L; finite and positive.<br>`angle`: Included angle in radians; finite and strictly between 0 and pi. | `rm_viewfactor_strips_common_edge` |
| `VIEWFACTOR.PARALLEL_STRIPS_OFFSET` | `w1`: Source width in L; finite and positive.<br>`w2`: Target width in L; finite and positive.<br>`s`: Offset between strip starts in L; finite.<br>`h`: Perpendicular gap in L; finite and positive. | `rm_viewfactor_parallel_strips_offset` |
| `VIEWFACTOR.PARALLEL_CYLINDERS` | `r`: Radius in L; finite and positive.<br>`d`: Axis separation in L; finite and at least 2*r. | `rm_viewfactor_parallel_cylinders` |
| `VIEWFACTOR.CONCENTRIC_CYLINDERS` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner. | `rm_viewfactor_concentric_cylinders` |
| `VIEWFACTOR.PLANE_TO_TUBE_ROW` | `d`: Tube diameter in L; finite and positive.<br>`s`: Center pitch in L; finite and at least d. | `rm_viewfactor_plane_to_tube_row` |
| `VIEWFACTOR.STRIP_TO_CYLINDER` | `r`: Radius in L; finite and positive.<br>`b1`: Start coordinate from axis projection in L; finite.<br>`b2`: End coordinate in L; finite and greater than b1.<br>`c`: Axis-to-plane distance in L; finite and greater than r. | `rm_viewfactor_strip_to_cylinder` |
| `VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL` | `r1`: Source radius in L; finite and positive.<br>`r2`: Target radius in L; finite and positive.<br>`d`: Axis separation in L; finite and at least r1+r2. | `rm_viewfactor_parallel_cylinders_unequal` |
| `VIEWFACTOR.CONE_LATERAL_TO_BASE` | `half_angle`: Half-angle at the apex in radians; finite, greater than 0 and less than pi/2. | `rm_viewfactor_cone_lateral_to_base` |
| `VIEWFACTOR.CONE_LATERAL_TO_LATERAL` | `half_angle`: Half-angle at the apex in radians; finite, greater than 0 and less than pi/2. | `rm_viewfactor_cone_lateral_to_lateral` |
| `VIEWFACTOR.FRUSTUM_END_TO_LATERAL` | `r_end`: Source end radius in L; finite and positive.<br>`r_other`: Other end radius in L; finite and positive.<br>`h`: Axial height in L; finite and positive. | `rm_viewfactor_frustum_end_to_lateral` |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_END` | `r_end`: Target end radius in L; finite and positive.<br>`r_other`: Other end radius in L; finite and positive.<br>`h`: Axial height in L; finite and positive. | `rm_viewfactor_frustum_lateral_to_end` |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL` | `r1`: One end radius in L; finite and positive.<br>`r2`: Other end radius in L; finite and positive.<br>`h`: Axial height in L; finite and positive. | `rm_viewfactor_frustum_lateral_to_lateral` |

Rectangle ranges contain exactly four coordinates `(x0,x1,y0,y1)`. For the
perpendicular pair, the second rectangle's x coordinates denote z. Triangle
vertex ranges each contain three coordinates; their plane must be nondegenerate
and clear of the origin. Summation and reciprocity allow the core's small
rounding tolerance. Reciprocity also requires the reverse factor to be at most 1.
Crossed strings must produce a factor in [0,1].

`GRAY_ENCLOSURE_HEAT_FLOWS` takes seven arguments, including numeric scratch
ranges `work` and `q`. The XLL copies them; worksheet inputs remain unchanged.
Its result spills into **one row of n cells**, each a net outward heat flow in
area times emissive-power-per-area units (W for m² and W/m²). Supply reciprocal
area/factor pairs and factor row sums within 2^-10 of 1. A singular system has
no value. This XLL limit and row orientation differ from the Office.js wrapper.

No worksheet argument selects an enum. For C callers, the status-kind enum
numbers are 0 (`OK`), 1 (`INVALID_INPUT`), 2 (`NO_VALUE`), 3 (`NULL_POINTER`),
4 (`PANIC`), and 5 (`UNKNOWN_ERROR`). The full C status may also encode an
argument position; decode it as described in the C API document.

## Numbers with an uncertainty

Use this section only when you measured an input and want its uncertainty in the result. Existing formulas do not change: the name, the arguments and the result of every function above stay as they are.

A cell holds one number, so the same name cannot return a value and a standard deviation. Each function above that has an uncertain form in the C library has a sibling with `_U` at the end. Give the inputs in the same order as the plain function, then one standard deviation for each input in the same order (in the unit of the input). The result is a row of three cells: value, std_dev and note.

| Plain formula | Formula with uncertainty |
| --- | --- |
| `=VIEWFACTOR.CYLINDER_END_TO_END(1,2)` | `=VIEWFACTOR.CYLINDER_END_TO_END_U(1,2,0.01,0.02)` |

- The value has the same bits as the plain result.
- An empty standard deviation cell counts as 0. If all are 0, std_dev is 0.
- The note cell is empty, or holds the near_limit warning as text. The result is complete.
- An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell.
- A refused call, for example a negative, infinite or NaN standard deviation, gives `#NUM!`, as a bad input does in a plain call. An XLL error cell cannot carry text; the reason is in the C error detail.
- A count (`shields`) has no standard deviation. A range, as in `PARALLEL_RECTANGLES_OFFSET_U`, is followed by a range of standard deviations of the same shape.
- Not available with uncertainty: `SUMMATION_REMAINDER`, `GRAY_ENCLOSURE_HEAT_FLOWS` and `SPHERE_TO_TRIANGLE`.

| Excel name | XLL export | C function |
| --- | --- | --- |
| `VIEWFACTOR.CYLINDER_END_TO_END_U` | `xll_cylinder_end_to_end_u` | `rm_viewfactor_cylinder_end_to_end_u` |
| `VIEWFACTOR.CYLINDER_END_TO_SIDE_U` | `xll_cylinder_end_to_side_u` | `rm_viewfactor_cylinder_end_to_side_u` |
| `VIEWFACTOR.CYLINDER_SIDE_TO_END_U` | `xll_cylinder_side_to_end_u` | `rm_viewfactor_cylinder_side_to_end_u` |
| `VIEWFACTOR.CYLINDER_SIDE_TO_SELF_U` | `xll_cylinder_side_to_self_u` | `rm_viewfactor_cylinder_side_to_self_u` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER_U` | `xll_coaxial_cylinders_outer_to_inner_u` | `rm_viewfactor_coaxial_cylinders_outer_to_inner_u` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER_U` | `xll_coaxial_cylinders_inner_to_outer_u` | `rm_viewfactor_coaxial_cylinders_inner_to_outer_u` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF_U` | `xll_coaxial_cylinders_outer_to_self_u` | `rm_viewfactor_coaxial_cylinders_outer_to_self_u` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END_U` | `xll_coaxial_cylinders_outer_to_end_u` | `rm_viewfactor_coaxial_cylinders_outer_to_end_u` |
| `VIEWFACTOR.COAXIAL_DISKS_U` | `xll_coaxial_disks_u` | `rm_viewfactor_coaxial_disks_u` |
| `VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS_U` | `xll_disk_to_coaxial_annulus_u` | `rm_viewfactor_disk_to_coaxial_annulus_u` |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK_U` | `xll_annulus_to_coaxial_disk_u` | `rm_viewfactor_annulus_to_coaxial_disk_u` |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS_U` | `xll_annulus_to_coaxial_annulus_u` | `rm_viewfactor_annulus_to_coaxial_annulus_u` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_U` | `xll_element_to_parallel_rectangle_u` | `rm_viewfactor_element_to_parallel_rectangle_u` |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_U` | `xll_element_to_perpendicular_rectangle_u` | `rm_viewfactor_element_to_perpendicular_rectangle_u` |
| `VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK_U` | `xll_element_to_coaxial_disk_u` | `rm_viewfactor_element_to_coaxial_disk_u` |
| `VIEWFACTOR.ELEMENT_TO_SPHERE_U` | `xll_element_to_sphere_u` | `rm_viewfactor_element_to_sphere_u` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET_U` | `xll_element_to_parallel_rectangle_offset_u` | `rm_viewfactor_element_to_parallel_rectangle_offset_u` |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET_U` | `xll_element_to_perpendicular_rectangle_offset_u` | `rm_viewfactor_element_to_perpendicular_rectangle_offset_u` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET_U` | `xll_element_to_parallel_disk_offset_u` | `rm_viewfactor_element_to_parallel_disk_offset_u` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET_U` | `xll_element_to_parallel_annulus_offset_u` | `rm_viewfactor_element_to_parallel_annulus_offset_u` |
| `VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET_U` | `xll_parallel_rectangles_offset_u` | `rm_viewfactor_parallel_rectangles_offset_u` |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET_U` | `xll_perpendicular_rectangles_offset_u` | `rm_viewfactor_perpendicular_rectangles_offset_u` |
| `VIEWFACTOR.PARALLEL_RECTANGLES_U` | `xll_parallel_rectangles_u` | `rm_viewfactor_parallel_rectangles_u` |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_U` | `xll_perpendicular_rectangles_u` | `rm_viewfactor_perpendicular_rectangles_u` |
| `VIEWFACTOR.RECIPROCITY_U` | `xll_reciprocity_u` | `rm_viewfactor_reciprocity_u` |
| `VIEWFACTOR.TWO_SURFACE_EXCHANGE_U` | `xll_two_surface_exchange_u` | `rm_viewfactor_two_surface_exchange_u` |
| `VIEWFACTOR.RERADIATING_EXCHANGE_U` | `xll_reradiating_exchange_u` | `rm_viewfactor_reradiating_exchange_u` |
| `VIEWFACTOR.SHIELDED_PLATES_EXCHANGE_U` | `xll_shielded_plates_exchange_u` | `rm_viewfactor_shielded_plates_exchange_u` |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_DISK_U` | `xll_sphere_to_coaxial_disk_u` | `rm_viewfactor_sphere_to_coaxial_disk_u` |
| `VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER_U` | `xll_sphere_to_rectangle_corner_u` | `rm_viewfactor_sphere_to_rectangle_corner_u` |
| `VIEWFACTOR.CONCENTRIC_SPHERES_U` | `xll_concentric_spheres_u` | `rm_viewfactor_concentric_spheres_u` |
| `VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET_U` | `xll_sphere_to_parallel_rectangle_offset_u` | `rm_viewfactor_sphere_to_parallel_rectangle_offset_u` |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS_U` | `xll_sphere_to_coaxial_annulus_u` | `rm_viewfactor_sphere_to_coaxial_annulus_u` |
| `VIEWFACTOR.CROSSED_STRINGS_U` | `xll_crossed_strings_u` | `rm_viewfactor_crossed_strings_u` |
| `VIEWFACTOR.PARALLEL_STRIPS_U` | `xll_parallel_strips_u` | `rm_viewfactor_parallel_strips_u` |
| `VIEWFACTOR.STRIPS_COMMON_EDGE_U` | `xll_strips_common_edge_u` | `rm_viewfactor_strips_common_edge_u` |
| `VIEWFACTOR.PARALLEL_STRIPS_OFFSET_U` | `xll_parallel_strips_offset_u` | `rm_viewfactor_parallel_strips_offset_u` |
| `VIEWFACTOR.PARALLEL_CYLINDERS_U` | `xll_parallel_cylinders_u` | `rm_viewfactor_parallel_cylinders_u` |
| `VIEWFACTOR.CONCENTRIC_CYLINDERS_U` | `xll_concentric_cylinders_u` | `rm_viewfactor_concentric_cylinders_u` |
| `VIEWFACTOR.PLANE_TO_TUBE_ROW_U` | `xll_plane_to_tube_row_u` | `rm_viewfactor_plane_to_tube_row_u` |
| `VIEWFACTOR.STRIP_TO_CYLINDER_U` | `xll_strip_to_cylinder_u` | `rm_viewfactor_strip_to_cylinder_u` |
| `VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL_U` | `xll_parallel_cylinders_unequal_u` | `rm_viewfactor_parallel_cylinders_unequal_u` |
| `VIEWFACTOR.CONE_LATERAL_TO_BASE_U` | `xll_cone_lateral_to_base_u` | `rm_viewfactor_cone_lateral_to_base_u` |
| `VIEWFACTOR.CONE_LATERAL_TO_LATERAL_U` | `xll_cone_lateral_to_lateral_u` | `rm_viewfactor_cone_lateral_to_lateral_u` |
| `VIEWFACTOR.FRUSTUM_END_TO_LATERAL_U` | `xll_frustum_end_to_lateral_u` | `rm_viewfactor_frustum_end_to_lateral_u` |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_END_U` | `xll_frustum_lateral_to_end_u` | `rm_viewfactor_frustum_lateral_to_end_u` |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL_U` | `xll_frustum_lateral_to_lateral_u` | `rm_viewfactor_frustum_lateral_to_lateral_u` |

## Errors

| Failure | Worksheet result |
| --- | --- |
| Invalid numeric domain or geometry; core invalid input or no value | `#NUM!` |
| Invalid shield count, invalid enclosure count, or wrong rectangle/vertex range length | `#NUM!` |
| Range coercion failure, a nonnumeric range cell, allocation failure, or other C failure | `#VALUE!` |

The Excel C API error enum uses 36 for `#NUM!` and 15 for `#VALUE!`.
These are Excel error operands, not ordinary numeric results. Scalar arguments
are registered as numbers and Excel performs their scalar coercion. This is
not the Office.js error adapter. Correct a bad input before recalculating.

## Build

The XLL needs `x86_64-w64-mingw32-gcc`, the Rust target
`x86_64-pc-windows-gnu`, and Wine to run the test program.
Build the Windows C static library offline with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-viewfactor-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-viewfactor-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links `excel-xll/src/xll.c` with that library and the native libraries
reported by Rust. The output is `target/xll/ricemath_viewfactor.xll`.
It also builds `target/xll/harness.exe`. There is no signing step or certificate
placeholder in the build. Do not publish these artifacts.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations of public
Excel C API facts, rather than copied SDK code. No Microsoft SDK file is in the
tree or fetched by the build. The declarations are covered by this repository's
`MIT OR Apache-2.0` licence; this does not claim a licence to Microsoft SDK files.
No additional source citation or locator is claimed here.

Compile-time size checks pin the Windows x64 layout: pointers are 8 bytes,
`XCHAR` is 2 bytes, the `XLOPER12` type tag is at byte 24, and the complete
operand occupies 32 bytes. The harness checks callbacks, registrations,
lifecycle exports, numeric results, ranges, and error operands against these
declarations. These checks do not replace tests in Excel that you run yourself.

## Example

Enter `=VIEWFACTOR.CYLINDER_END_TO_END(2,3)`,
`=VIEWFACTOR.SPHERE_TO_COAXIAL_DISK(2,3)`, and
`=VIEWFACTOR.PARALLEL_STRIPS(2,3)` in separate cells, using one length unit.
The negative-radius formula `=VIEWFACTOR.CYLINDER_END_TO_END(-1,3)` produces
`#NUM!`. The harness prints these results with 12 significant digits (`%.12g`):

<!-- expected output of the XLL harness example -->
```text
VIEWFACTOR.CYLINDER_END_TO_END(2,3) = 0.25
VIEWFACTOR.SPHERE_TO_COAXIAL_DISK(2,3) = 0.0839748528311
VIEWFACTOR.PARALLEL_STRIPS(2,3) = 0.302775637732
VIEWFACTOR.CYLINDER_END_TO_END(-1,3) = #NUM!
```

## Technical notes

### Build with the gate

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc`, Rust target
`x86_64-pc-windows-gnu`, and Wine for execution. Missing optional tools are
reported as skipped; a green gate alone does not prove a skipped XLL step.

### Lint and tests

The gate compiles both the XLL and harness with MinGW GCC, C11, `-O2`,
`-Wall -Wextra -Wpedantic -Werror`, and these additional flags:

```text
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It uses `-Icapi/include -Iexcel-xll/src`, runs clang-tidy when installed with
`excel-xll/.clang-tidy` and target `x86_64-w64-mingw32`, and runs cppcheck when
installed with `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11`. Exceptions must name a check and
reason: `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`. This row adds no lint configuration.

The gate compiles `harness.c`, `replay.c` and `docs.c` as separate translation
units and links them into one harness. `harness.h` declares what they share.
The harness checks every registered Excel id in the
function table and compares this example's lines with exported UDF results.
It prints the first differing line and exits with a failure on mismatch,
missing document, missing marker, or missing function row.

The gate generates Rust fixture-result bits and replays them through the XLL
under Wine, together with error and range edge cases. Fixtures remain generated
by `tools/oracle`; the document example is captured from exported UDF calls.
After a gate build, rerun the harness from the repository root with:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_viewfactor.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is isolated in `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml` for this harness. A successful complete gate exits 0 with
`GATE GREEN` as its last line.

