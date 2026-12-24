# Choose a radiation view-factor guide

Find a dimensionless radiation view factor (configuration factor, shape factor) for your geometry,
or complete an enclosure with reciprocity and the summation rule.

## What you can compute

These task groups follow the [README](../../README.md) order. Use one consistent unit for all lengths in a call.

- [Compute rectangle view factors](rectangle-view-factors.md): Choose equal opposed rectangles, perpendicular rectangles with a common edge, or parallel rectangles with offsets.
- [Compute disk and cylinder enclosure view factors](disk-and-cylinder-view-factors.md): Compute coaxial disk, annulus, and closed-cylinder end and side factors.
- [Compute sphere view factors](sphere-view-factors.md): Compute sphere-to-disk, sphere-to-rectangle and concentric-sphere factors.
- [Compute strip and tube view factors with crossed strings](strip-and-tube-view-factors.md): Compute infinitely long strip, cylinder and tube-row factors with Hottel's crossed strings and closed forms.
- [Compute differential element view factors](differential-element-view-factors.md): Compute a plane element's factor to a rectangle, coaxial disk or sphere.
- [Complete enclosure view factors](reciprocity-and-summation-rule.md): Reverse a known factor with areas or find the last unknown factor from one surface.

## Which function do I need?

| Question or common search words | Public function | Guide |
|---|---|---|
| Equal facing rectangles, directly opposed plates? | `parallel_rectangles` | [Rectangles](rectangle-view-factors.md) |
| Perpendicular rectangles sharing an edge, right-angle corner? | `perpendicular_rectangles` | [Rectangles](rectangle-view-factors.md) |
| Offset parallel rectangles, unequal plates, displaced corners? | `parallel_rectangles_offset`, `Rect` | [Rectangles](rectangle-view-factors.md) |
| Coaxial circular disks, parallel circles? | `coaxial_disks` | [Disks and cylinders](disk-and-cylinder-view-factors.md) |
| Disk to annulus, circular ring? | `disk_to_coaxial_annulus` | [Disks and cylinders](disk-and-cylinder-view-factors.md) |
| Closed cylinder, end to opposite end or curved wall? | `cylinder_end_to_end`, `cylinder_end_to_side` | [Disks and cylinders](disk-and-cylinder-view-factors.md) |
| Cylinder side to one end or itself, concave wall? | `cylinder_side_to_end`, `cylinder_side_to_self` | [Disks and cylinders](disk-and-cylinder-view-factors.md) |
| Sphere to disk or rectangle, centre over a corner? | `sphere_to_coaxial_disk`, `sphere_to_rectangle_corner` | [Spheres](sphere-view-factors.md) |
| Concentric spherical shells, outer sphere to inner? | `concentric_spheres` | [Spheres](sphere-view-factors.md) |
| Hottel's crossed strings, 2D enclosure string lengths? | `crossed_strings` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Equal opposed strips, infinitely long parallel plates? | `parallel_strips` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Strips with a common edge at an angle? | `strips_common_edge` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Offset or unequal parallel strips, signed displacement? | `parallel_strips_offset` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Equal parallel cylinders, infinitely long tubes? | `parallel_cylinders` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Concentric cylinders, outer tube to inner? | `concentric_cylinders` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Plane to tube bank or tube row, pitch and diameter? | `plane_to_tube_row` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Strip to parallel cylinder, axis above strip bounds? | `strip_to_cylinder` | [Strips and tubes](strip-and-tube-view-factors.md) |
| Differential area, small plane element to a corner rectangle? | `element_to_parallel_rectangle`, `element_to_perpendicular_rectangle` | [Differential element](differential-element-view-factors.md) |
| Differential element to axial disk or sphere on its normal? | `element_to_coaxial_disk`, `element_to_sphere` | [Differential element](differential-element-view-factors.md) |
| Reverse F12 to F21, reciprocity, area ratio? | `reciprocity` | [Enclosure relations](reciprocity-and-summation-rule.md) |
| Missing enclosure factor, sum to one, self-view? | `summation_remainder` | [Enclosure relations](reciprocity-and-summation-rule.md) |

If your inputs are measured and you want the `+/-` of the result, read [Numbers with an uncertainty](numbers-with-an-uncertainty.md) after you can use the plain calls.

For input domains, errors and measured fixture accuracy, read the selected guide.
The [README function table](../../README.md#functions-find-a-view-factor-for-your-geometry) gives units and argument summaries.
The [validation report](../validation-report.json) and [design plan](../../PLAN.md) describe validation and release scope.
