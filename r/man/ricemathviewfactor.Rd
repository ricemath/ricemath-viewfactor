\name{ricemathviewfactor}
\alias{ricemathviewfactor}
\alias{version}
\alias{reciprocity}
\alias{parallel_rectangles}
\alias{perpendicular_rectangles}
\alias{coaxial_disks}
\alias{disk_to_coaxial_annulus}
\alias{cylinder_end_to_end}
\alias{cylinder_end_to_side}
\alias{cylinder_side_to_end}
\alias{cylinder_side_to_self}
\alias{sphere_to_coaxial_disk}
\alias{sphere_to_rectangle_corner}
\alias{concentric_spheres}
\alias{crossed_strings}
\alias{parallel_strips}
\alias{strips_common_edge}
\alias{parallel_strips_offset}
\alias{parallel_cylinders}
\alias{concentric_cylinders}
\alias{plane_to_tube_row}
\alias{strip_to_cylinder}
\alias{element_to_parallel_rectangle}
\alias{element_to_perpendicular_rectangle}
\alias{element_to_coaxial_disk}
\alias{element_to_sphere}
\alias{parallel_rectangles_offset}
\alias{summation_remainder}
\alias{coaxial_cylinders_outer_to_inner}
\alias{coaxial_cylinders_inner_to_outer}
\alias{coaxial_cylinders_outer_to_self}
\alias{coaxial_cylinders_outer_to_end}
\alias{annulus_to_coaxial_disk}
\alias{annulus_to_coaxial_annulus}
\alias{element_to_parallel_rectangle_offset}
\alias{element_to_perpendicular_rectangle_offset}
\alias{element_to_parallel_disk_offset}
\alias{element_to_parallel_annulus_offset}
\alias{perpendicular_rectangles_offset}
\alias{two_surface_exchange}
\alias{reradiating_exchange}
\alias{sphere_to_parallel_rectangle_offset}
\alias{sphere_to_coaxial_annulus}
\alias{parallel_cylinders_unequal}
\alias{cone_lateral_to_base}
\alias{cone_lateral_to_lateral}
\alias{frustum_end_to_lateral}
\alias{frustum_lateral_to_end}
\alias{frustum_lateral_to_lateral}
\alias{shielded_plates_exchange}
\alias{sphere_to_triangle}
\alias{gray_enclosure_heat_flows}
\title{Radiation view factors}
\description{
Each function gives a view factor between two shapes, or a heat exchange that uses view factors. Lengths use one unit, areas use its square and angles are in radian. A view factor is a number from 0 to 1 with no unit. An input that the library does not allow gives an R error with the kind, the name of the input and the reason.
}
\usage{
version()
reciprocity(f12, a1, a2)
parallel_rectangles(a, b, c)
perpendicular_rectangles(w, h, l)
coaxial_disks(r1, r2, h)
disk_to_coaxial_annulus(r1, r_inner, r_outer, h)
cylinder_end_to_end(r, h)
cylinder_end_to_side(r, h)
cylinder_side_to_end(r, h)
cylinder_side_to_self(r, h)
sphere_to_coaxial_disk(r, h)
sphere_to_rectangle_corner(a, b, h)
concentric_spheres(r_inner, r_outer)
crossed_strings(crossed, uncrossed, w1)
parallel_strips(w, h)
strips_common_edge(w1, w2, angle)
parallel_strips_offset(w1, w2, s, h)
parallel_cylinders(r, d)
concentric_cylinders(r_inner, r_outer)
plane_to_tube_row(d, s)
strip_to_cylinder(r, b1, b2, c)
element_to_parallel_rectangle(a, b, c)
element_to_perpendicular_rectangle(a, b, c)
element_to_coaxial_disk(r, h)
element_to_sphere(r, d)
parallel_rectangles_offset(r1, r2, z)
summation_remainder(known)
coaxial_cylinders_outer_to_inner(r_inner, r_outer, l)
coaxial_cylinders_inner_to_outer(r_inner, r_outer, l)
coaxial_cylinders_outer_to_self(r_inner, r_outer, l)
coaxial_cylinders_outer_to_end(r_inner, r_outer, l)
annulus_to_coaxial_disk(r_inner, r_outer, r2, h)
annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h)
element_to_parallel_rectangle_offset(x0, x1, y0, y1, c)
element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1)
element_to_parallel_disk_offset(r, h, e)
element_to_parallel_annulus_offset(r_inner, r_outer, h, e)
perpendicular_rectangles_offset(r1, r2)
two_surface_exchange(e1, e2, a1, a2, f12)
reradiating_exchange(e1, e2, a1, a2, f12)
sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h)
sphere_to_coaxial_annulus(r_inner, r_outer, h)
parallel_cylinders_unequal(r1, r2, d)
cone_lateral_to_base(half_angle)
cone_lateral_to_lateral(half_angle)
frustum_end_to_lateral(r_end, r_other, h)
frustum_lateral_to_end(r_end, r_other, h)
frustum_lateral_to_lateral(r1, r2, h)
shielded_plates_exchange(e1, e2, e_shield, shields)
sphere_to_triangle(p0, p1, p2)
gray_enclosure_heat_flows(f, area, emissivity, eb)
}
\value{
A number (the view factor or the exchange). \code{version} gives the native library version as one string. \code{gray_enclosure_heat_flows} gives a vector with one net heat flow for each wall.
}
\examples{
parallel_rectangles(2, 2, 1)
concentric_spheres(1, 2)
}
\keyword{math}
