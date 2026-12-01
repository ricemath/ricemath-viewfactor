# Release 0.1 owner checklist

Release 0.1 is prepared. Nothing is published. The gate result for this release head must be recorded after the final gate run.

## Before first publish

1. Review the MIT and Apache-2.0 licence terms and confirm the release licence.
2. If a citation will say the Howell catalogue was read, check its terms of use first. It was not read for this release.
3. Review source and citation statements, including `PROVENANCE.md` and `CITATION.cff`.
4. Set `publish = true` in `Cargo.toml` only when ready to publish.
5. Review `cargo package --list` for included and excluded files.
6. Run `cargo publish --dry-run` and review its output.
7. Create and verify the 0.1.0 tag after the owner approves the release.

## Open points recorded in PLAN.md

- Closed forms have not been checked against printed catalogue tables.
- Route X covers 7 of 26 functions; other functions have route S and route P only.
- MSRV 1.85 has not been tested with a 1.85 toolchain.
- CI workflow is not present; adding one remains an owner step.
- Runtime speed has not been measured.

### Adjustments 1 to 5

1. Monte Carlo ray tracing and a radiation network solver are deferred; they need separate interfaces and validation.
2. The crate has no general numerical polygon method; fixture inputs do not cover polygons.
3. Forms have `read: none`; the Howell catalogue terms are unchecked and no printed tables were compared.
4. Functions return `Result<T, Error>`; there is no validity range or `Estimate` type.
5. Perpendicular rectangles in any position and finite coaxial cylinders are deferred.

## Measured agreement

Worst value across f32 and f64, in units of each fixture bound:

| Function | Worst agreement |
|---|---:|
| `reciprocity` | 0.596 |
| `summation_remainder` | 0.362 |
| `parallel_rectangles` | 1.823 |
| `perpendicular_rectangles` | 1.682 |
| `coaxial_disks` | 1.189 |
| `disk_to_coaxial_annulus` | 0.941 |
| `cylinder_end_to_end` | 1.115 |
| `cylinder_end_to_side` | 1.307 |
| `cylinder_side_to_end` | 1.563 |
| `cylinder_side_to_self` | 1.010 |
| `sphere_to_coaxial_disk` | 1.419 |
| `sphere_to_rectangle_corner` | 1.227 |
| `concentric_spheres` | 0.681 |
| `crossed_strings` | 0.105 |
| `parallel_strips` | 0.809 |
| `strips_common_edge` | 1.435 |
| `parallel_strips_offset` | 0.999 |
| `parallel_cylinders` | 1.649 |
| `concentric_cylinders` | 0.083 |
| `plane_to_tube_row` | 0.914 |
| `strip_to_cylinder` | 1.111 |
| `element_to_parallel_rectangle` | 1.756 |
| `element_to_perpendicular_rectangle` | 1.831 |
| `element_to_coaxial_disk` | 0.760 |
| `element_to_sphere` | 0.681 |
| `parallel_rectangles_offset` | 0.490 |

## Gate result

Pending final `tools/gate.sh` run for release head.
