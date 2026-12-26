# ricemath-viewfactor

Radiation view factors for a person who needs the number and not the theory. Each function below answers one question about heat that travels between two shapes.

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

In Rust, the measured-value type of the `_u` functions is shared by the ricemath libraries (`ricemath_core::measured`).

## In plain words

When two surfaces have different temperatures, they swap heat as [thermal radiation](https://en.wikipedia.org/wiki/Thermal_radiation). This library gives the share of the radiation that leaves one surface and lands on another. Engineers call this share the [view factor](https://en.wikipedia.org/wiki/View_factor).

![Surface 1 sends radiation in many directions. The solid rays reach surface 2. The dashed rays miss it. The view factor is the share that reaches surface 2.](../images/view-factor-idea.svg)

A view factor is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). You need no theory: you give sizes and distances, and you get the number.

**What you can do with it:**

- Find how much radiation reaches a wall from an equal wall that faces it: [parallel_rectangles](#parallel_rectangles). Use [parallel_rectangles_offset](#parallel_rectangles_offset) when the walls differ in size or sit side by side.
- Find the exchange between a floor and a wall, or two sides of a box: [perpendicular_rectangles](#perpendicular_rectangles).
- Find how the two ends and the side of a can-shaped oven, tank or cavity see each other: [cylinder_end_to_end](#cylinder_end_to_end), [cylinder_end_to_side](#cylinder_end_to_side), [cylinder_side_to_end](#cylinder_side_to_end) and [cylinder_side_to_self](#cylinder_side_to_self).
- Find the exchange between round plates and rings that share one axis: [coaxial_disks](#coaxial_disks) and [disk_to_coaxial_annulus](#disk_to_coaxial_annulus).
- Find how much of a lamp or a hot ball reaches a target: [sphere_to_coaxial_disk](#sphere_to_coaxial_disk), [sphere_to_rectangle_corner](#sphere_to_rectangle_corner) and [concentric_spheres](#concentric_spheres).
- Treat long pipes, plates and tube rows as flat <abbr title="two-dimensional: the shape is the same along its whole length, so a flat drawing shows it">2D</abbr> pictures: [parallel_strips](#parallel_strips), [parallel_cylinders](#parallel_cylinders), [plane_to_tube_row](#plane_to_tube_row) and [crossed_strings](#crossed_strings).
- Find what a small sensor or a person sees: [element_to_parallel_rectangle](#element_to_parallel_rectangle), [element_to_coaxial_disk](#element_to_coaxial_disk) and [element_to_sphere](#element_to_sphere).
- Complete an <abbr title="a closed space whose walls all see each other">enclosure</abbr>: get the reverse direction with [reciprocity](#reciprocity), and the last share with [summation_remainder](#summation_remainder). Run many cases at once with [concentric_spheres_batch](#concentric_spheres_batch) and the other batch functions (Rust only).

**Who uses it:**

- Furnace and oven designers. They need to know how much of the hot wall radiation reaches the load.
- Boiler and [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger) engineers. They need the share of a wall that a row of tubes sees ([plane_to_tube_row](#plane_to_tube_row)).
- Spacecraft engineers. A satellite panel loses or gains heat mostly by radiation, so the shapes in view decide the temperature.
- Safety and sensor engineers. They find how much heat from a hot wall or a lamp reaches a small sensor or a person ([element_to_parallel_rectangle](#element_to_parallel_rectangle)).
- Students and scientists. They check their own work with known closed forms.

**Main topics:**

- [Thermal radiation](https://en.wikipedia.org/wiki/Thermal_radiation): heat that travels as light does, with no air or contact needed.
- [View factor](https://en.wikipedia.org/wiki/View_factor): the share of the radiation of one surface that lands on another. It is also called configuration factor or shape factor.
- [Reciprocity and the summation rule](https://en.wikipedia.org/wiki/View_factor): two rules that give the missing view factors of a closed space ([reciprocity](#reciprocity), [summation_remainder](#summation_remainder)).
- [Cylinder](https://en.wikipedia.org/wiki/Cylinder), [disk](https://en.wikipedia.org/wiki/Disk_%28mathematics%29), [annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29), [rectangle](https://en.wikipedia.org/wiki/Rectangle) and [sphere](https://en.wikipedia.org/wiki/Sphere): the shapes for which the library has a closed form.
- [Hottel's crossed strings](https://en.wikipedia.org/wiki/Hoyt_C._Hottel): a way to find a view factor in a flat 2D picture from four string lengths ([crossed_strings](#crossed_strings)).
- [Closed-form expressions](https://en.wikipedia.org/wiki/Closed-form_expression): each answer comes from one formula, with no repeat loop.
- [Avoiding cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation): the code writes each formula so that it keeps its digits for very small and very large shapes.

**A small example.** Two square walls, each 1 metre by 1 metre, face each other 1 metre apart:

```rust
use ricemath_viewfactor::parallel_rectangles;

let f = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
// f is 0.199824895698387 (within 1e-14): about one fifth.
```

About one fifth of the radiation that leaves one wall lands on the other wall. A cube has six such squares. By symmetry and the summation rule, each of the four side faces of a cube gets (1 - 0.19982...) / 4 = 0.200043776075403 of what the top face sends out.

Use any length unit, but use the same unit for all lengths in one call: a view factor depends only on ratios of lengths.

## Words to know

- **[Radiation](https://en.wikipedia.org/wiki/Thermal_radiation):** Heat that travels as light does, with no air or contact needed. A hot oven wall warms a pot this way.
- **Surface:** One part of the boundary of a space, such as a wall, a plate or a pipe.
- **[View factor](https://en.wikipedia.org/wiki/View_factor):** The share of the radiation that leaves one surface and lands straight on another surface. It is a number from 0 to 1. Other names are configuration factor and shape factor.
- **Enclosure:** A closed space whose walls all see each other. The view factors from one wall to all walls add up to 1.
- **[Summation rule](https://en.wikipedia.org/wiki/View_factor):** The rule that all view factors from one surface of an enclosure add up to 1.
- **[Reciprocity](https://en.wikipedia.org/wiki/View_factor):** The rule that links the two directions between two surfaces: area 1 times F12 equals area 2 times F21.
- **Differential element:** A very small flat patch of a surface, so small that you can treat it as a point.
- **Coaxial:** Having the same centre line (axis).
- **[Disk](https://en.wikipedia.org/wiki/Disk_%28mathematics%29):** A flat round plate.
- **[Annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29):** A flat ring: a disk with a round hole in the middle.
- **[Cylinder](https://en.wikipedia.org/wiki/Cylinder):** A round tube or can. A closed cylinder has a flat end at each side.
- **[Sphere](https://en.wikipedia.org/wiki/Sphere):** A ball. Every point of its surface has the same distance from its centre.
- **[Concentric](https://en.wikipedia.org/wiki/Concentric_objects):** Having the same centre.
- **Strip:** A flat surface that is very long in one direction, so its ends do not matter.
- **2D (two-dimensional):** A shape that has the same cross-section along its whole length, so you can draw it as a flat picture.
- **[Crossed strings](https://en.wikipedia.org/wiki/Hoyt_C._Hottel):** A method of Hottel. You stretch strings between the ends of two strips and use their lengths to find the view factor.
- **Pitch:** The distance between the centres of two next tubes in a row.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** A unit of angle. A half turn is about 3.14159 radian (pi).
- **[Closed form](https://en.wikipedia.org/wiki/Closed-form_expression):** A formula that gives the answer in one step, with no repeat loop.
- **[Solid angle](https://en.wikipedia.org/wiki/Solid_angle):** How large a surface looks from one point, as a share of the whole sphere of directions around that point.
- **[Arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions):** The inverse of the tangent: it turns a ratio back into an angle (`atan`).
- **[Cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation):** The loss of digits when you subtract two nearly equal numbers.
- **[Emissivity](https://en.wikipedia.org/wiki/Emissivity):** How well a surface radiates, compared with a perfect radiator. It is a number from 0 to 1.
- **[Gray surface](https://en.wikipedia.org/wiki/Gray_body):** A surface whose emissivity is the same for all wavelengths.
- **Slice:** In Rust, a view of a list of numbers in memory. The batch functions take slices.
- **Lane:** One place in the slices of a batch function: one element, with its own result or error.
- **Kernel:** The small piece of code that runs the lanes of a batch function. It can use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions to do several lanes at once.

Every function works for `f32` and for `f64` numbers (single and double precision [floating-point numbers](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)). Angles are in radian.

## How the parts fit together

![Two equal rectangles that face each other, and two rectangles that share an edge at a right angle, with the sides named as in the functions.](../images/rectangle-layouts.svg)

- **Pick the group that matches your shapes.** The sections below are in these groups: closed cylinder, disks, rectangles, spheres, strips and tubes (2D), differential elements, relations and batch functions.
- **Rectangles:** [parallel_rectangles](#parallel_rectangles) is the special case of [parallel_rectangles_offset](#parallel_rectangles_offset) for equal rectangles that face each other. [perpendicular_rectangles](#perpendicular_rectangles) is for rectangles that share an edge.
- **Disks:** [disk_to_coaxial_annulus](#disk_to_coaxial_annulus) is a difference of two [coaxial_disks](#coaxial_disks) values. [cylinder_end_to_end](#cylinder_end_to_end) is [coaxial_disks](#coaxial_disks) with equal radii.
- **Closed cylinder:** the four functions are linked by the two rules. From one end, [cylinder_end_to_end](#cylinder_end_to_end) plus [cylinder_end_to_side](#cylinder_end_to_side) is 1. [cylinder_side_to_end](#cylinder_side_to_end) comes from reciprocity. [cylinder_side_to_self](#cylinder_side_to_self) is 1 minus two times that value.

![A closed can with its two ends and its side, and the four view factors for radius equal to height.](../images/cylinder-can-view-factors.svg)

- **Spheres:** [sphere_to_rectangle_corner](#sphere_to_rectangle_corner) and [sphere_to_coaxial_disk](#sphere_to_coaxial_disk) are for a target that the ball sees. [concentric_spheres](#concentric_spheres) is for a ball inside a ball.
- **2D (long shapes):** [crossed_strings](#crossed_strings) is the general rule. [parallel_strips_offset](#parallel_strips_offset) applies it to strips, and [parallel_strips](#parallel_strips) is its case for equal strips. [strips_common_edge](#strips_common_edge) is for strips that meet at an angle. [parallel_cylinders](#parallel_cylinders), [concentric_cylinders](#concentric_cylinders), [plane_to_tube_row](#plane_to_tube_row) and [strip_to_cylinder](#strip_to_cylinder) are for pipes and tube rows.

![Strip 1 and strip 2 with the two crossed strings and the two uncrossed strings that Hottel's rule uses.](../images/crossed-strings.svg)

- **Differential elements:** the four `element_to_...` functions give the view factor from a tiny patch. They are the small-source versions of the rectangle, disk and sphere functions.
- **Relations:** [reciprocity](#reciprocity) gives the reverse direction of any result. [summation_remainder](#summation_remainder) gives the last unknown share of an enclosure.
- **Batch functions:** each one repeats a single-call function over many inputs ([concentric_spheres_batch](#concentric_spheres_batch), [reciprocity_batch](#reciprocity_batch), [two_surface_exchange_batch](#two_surface_exchange_batch)). [batch_kernel](#batch_kernel) tells you which code runs them.
- **The usual order of calls:** (1) choose the function for your shapes; (2) give all lengths in one unit; (3) call it and check for `Error::InvalidInput` or `Error::NoValue`; (4) use [reciprocity](#reciprocity) for the other direction and [summation_remainder](#summation_remainder) for the last share; (5) for many cases, use a batch function.

## Closed cylinder

A closed can: a side wall and two flat ends.

### cylinder_end_to_end

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `cylinder_end_to_end_u` takes one `Measured` (value and standard deviation) for each of `r`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks of the same radius.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/cylinder_enclosure.md#cylinder_end_to_end`](../../docs/methods/cylinder_enclosure.md#cylinder_end_to_end).
**More detail:** The two flat ends of the can are two equal disks on one axis. Only the ratio r/h counts. With x = r/h, the code finds s = sqrt(1 + (2x)^2) and den = (1 + 2x^2) + s, and then F = 2x^2 / den. A tall thin can (small x) gives a value near 0, because the ends see mostly the side wall. A flat can (large x) gives a value near 1. For r = h = 1 the result is 0.381966011250105.  
**How it fits:** Call [cylinder_end_to_side](#cylinder_end_to_side) for the rest of the end's view: the two results add up to 1. Use [coaxial_disks](#coaxial_disks) when the two disks have different radii.

### cylinder_end_to_side

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `cylinder_end_to_side_u` takes one `Measured` (value and standard deviation) for each of `r`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: what does not reach the other end reaches the side.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/cylinder_enclosure.md#cylinder_end_to_side`](../../docs/methods/cylinder_enclosure.md#cylinder_end_to_side).
**More detail:** Radiation that leaves one end lands on the other end or on the side wall, so the two shares add up to 1 (the [summation rule](https://en.wikipedia.org/wiki/View_factor)). The code does not subtract. It uses the same x, s and den as [cylinder_end_to_end](#cylinder_end_to_end) and gives F = (1 + s) / den. This keeps the digits for a long can (the result is near 1) and for a flat can (the result is small and positive). For r = h = 1 the result is 0.618033988749895.  
**How it fits:** Add [cylinder_end_to_end](#cylinder_end_to_end) to get 1. Use [cylinder_side_to_end](#cylinder_side_to_end) for the reverse direction.

### cylinder_side_to_end

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `cylinder_side_to_end_u` takes one `Measured` (value and standard deviation) for each of `r`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses reciprocity with the area of the side and the area of the end.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/cylinder_enclosure.md#cylinder_side_to_end`](../../docs/methods/cylinder_enclosure.md#cylinder_side_to_end).
**More detail:** This is the reverse of [cylinder_end_to_side](#cylinder_end_to_side). The side wall has more area than one end, so each end gets a smaller share. The code uses [reciprocity](https://en.wikipedia.org/wiki/View_factor) with the end area pi r^2 and the side area 2 pi r h. This gives F = (r/h / 2) times the end-to-side value. For r = h = 1 the result is 0.309016994374947.  
**How it fits:** Start from [cylinder_end_to_side](#cylinder_end_to_side). Use [cylinder_side_to_self](#cylinder_side_to_self) for the rest of the side's view, and [reciprocity](#reciprocity) for the general rule.

### cylinder_side_to_self

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `cylinder_side_to_self_u` takes one `Measured` (value and standard deviation) for each of `r`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: the side sees itself and the two ends.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/cylinder_enclosure.md#cylinder_side_to_self`](../../docs/methods/cylinder_enclosure.md#cylinder_side_to_self).
**More detail:** The side wall curves, so part of what it sends out lands on the side wall again. Everything else lands on one of the two ends. The [summation rule](https://en.wikipedia.org/wiki/View_factor) says F = 1 - 2 times [cylinder_side_to_end](#cylinder_side_to_end). That subtraction loses digits for a flat can, so the code uses the equal form delta = 1 / (s + 2x) with delta = s - 2x. For r = h = 1 the result is 0.381966011250105.  
**How it fits:** Compare it with [cylinder_side_to_end](#cylinder_side_to_end), which it uses in the sum. [summation_remainder](#summation_remainder) does the same sum for any enclosure.

## Disks

Round flat surfaces that share one axis.

### coaxial_disks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `coaxial_disks_u` takes one `Measured` (value and standard deviation) for each of `r1`, `r2`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/disk_pairs.md#coaxial_disks`](../../docs/methods/disk_pairs.md#coaxial_disks).
**More detail:** The two disks are parallel and share one axis. Let R1 = r1/h and R2 = r2/h. The result is F = 2 R2^2 / (1 + R1^2 + R2^2 + sqrt(1 + (R1 - R2)^2) sqrt(1 + (R1 + R2)^2)). The usual textbook form of this [closed form](https://en.wikipedia.org/wiki/Closed-form_expression) loses digits when the target disk is small. The code uses the rearranged form above, so a small target keeps its digits. For two disks of radius 1 at distance 1 the result is (3 - sqrt(5)) / 2, about 0.381966.  
**How it fits:** Use [disk_to_coaxial_annulus](#disk_to_coaxial_annulus) when the target has a hole. [cylinder_end_to_end](#cylinder_end_to_end) is the case of equal radii. Use [element_to_coaxial_disk](#element_to_coaxial_disk) when the source is a small patch.

### disk_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `disk_to_coaxial_annulus_u` takes one `Measured` (value and standard deviation) for each of `r1`, `r_inner`, `r_outer`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/disk_pairs.md#disk_to_coaxial_annulus`](../../docs/methods/disk_pairs.md#disk_to_coaxial_annulus).
**More detail:** An [annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29) is an outer disk with an inner disk taken away. So the result is [coaxial_disks](#coaxial_disks) from the source to the outer radius, minus [coaxial_disks](#coaxial_disks) from the source to the inner radius. An inner radius of 0 gives the full disk. A thin ring is a small difference of two close values, so it loses some digits: prefer `f64` for thin rings. For a disk of radius 1, an inner radius 0, an outer radius 1 and a distance 1, the result is (3 - sqrt(5)) / 2.  
**How it fits:** It calls the same maths as [coaxial_disks](#coaxial_disks). Use [coaxial_disks](#coaxial_disks) directly when the target has no hole.

## Rectangles

Flat four-sided surfaces.

### parallel_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `parallel_rectangles_u` takes one `Measured` (value and standard deviation) for each of `a`, `b`, `c`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/rectangle_pairs.md#parallel_rectangles`](../../docs/methods/rectangle_pairs.md#parallel_rectangles).
**More detail:** Both rectangles are a by b, and each corner of one lies on the normal through a corner of the other. Let X = a/c and Y = b/c. The catalogue formula has a logarithm and two [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) terms. The code sums three positive terms, and it uses a series when X or Y is below 1/4, so it avoids [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation). The result is accurate for small rectangles and for rectangles far apart, where F is close to X Y / pi. Two unit squares at distance 1 give 0.199824895698387.  
**How it fits:** Use [parallel_rectangles_offset](#parallel_rectangles_offset) for different sizes or a sideways shift. Use [perpendicular_rectangles](#perpendicular_rectangles) when the rectangles share an edge. Use [element_to_parallel_rectangle](#element_to_parallel_rectangle) when the source is a small patch.

### parallel_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `parallel_rectangles_offset_u` takes one `Rect` of `Measured` values (`x0`, `x1`, `y0`, `y1`) for each rectangle, then one `Measured` for the plane distance `z`. It gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/offset_rectangles.md#parallel_rectangles_offset`](../../docs/methods/offset_rectangles.md#parallel_rectangles_offset).
**More detail:** Each rectangle is a `Rect` with its corners. The code divides all lengths by z and adds or subtracts 16 corner terms, each with an [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) and a logarithm. A term is added when i + j + k + m is even and subtracted when it is odd. Two equal unit squares at distance 1 give 0.199824895698387, the same as [parallel_rectangles](#parallel_rectangles). The sum can lose digits when the rectangles are small or far apart, so prefer `f64` in that case.  
**How it fits:** Use [parallel_rectangles](#parallel_rectangles) for equal rectangles that face each other straight on. Use [perpendicular_rectangles](#perpendicular_rectangles) when the planes meet at a right angle.

### perpendicular_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `perpendicular_rectangles_u` takes one `Measured` (value and standard deviation) for each of `w`, `h`, `l`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two rectangles with a common edge at a right angle.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/rectangle_pairs.md#perpendicular_rectangles`](../../docs/methods/rectangle_pairs.md#perpendicular_rectangles).
**More detail:** Rectangle 1 is w by l and rectangle 2 is h by l, and they share the edge of length l at a right angle. With W = w/l and H = h/l, the formula has [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) terms and a logarithm. The code writes them in forms that avoid [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation). For a long common edge (small W and H) the result tends to the 2D value (w + h - sqrt(w^2 + h^2)) / (2 w), which [strips_common_edge](#strips_common_edge) gives at a right angle. Two unit squares give 0.200043776075403. If you swap w and h you get the reverse direction.  
**How it fits:** Use [parallel_rectangles](#parallel_rectangles) for rectangles in parallel planes. Use [reciprocity](#reciprocity) with the areas w l and h l to get the other direction. Use [element_to_perpendicular_rectangle](#element_to_perpendicular_rectangle) for a small patch.

### perpendicular_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on another rectangle in a plane at a right angle? The rectangles can have different sizes and positions.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. For `r1 = r2 = (0, 1, 0, 1)` the result is 0.200044 (COBOL: `0.200044`, status 0).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** None. The core has no uncertain form for this function, so there is no `_u` call and no COBOL record with a standard deviation.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It sums a corner function over the corners of the two rectangles with alternating signs.
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/offset_rectangles.md#perpendicular_rectangles_offset`](../../docs/methods/offset_rectangles.md#perpendicular_rectangles_offset).

## Polygons

Flat surfaces with any number of straight sides, in any position in space.

#### polygon_view_factor

**In plain words:** How much of the radiation that leaves one flat polygon lands on a second flat polygon, when the two walls stand in any position? Use it for two walls, panels or plates that no other function covers.

**Inputs:** `a` (list of corner points `[x, y, z]`, one length unit for all lengths): First polygon, corners in order. At least 3 corners, finite, with an area above 0, flat within `flat_tol`. The front side is the side from which the corners run counterclockwise. `b` (same form): Second polygon, with the same rules. `work` (list of points): Work memory that you give, at least `polygon_work_len(a.len(), b.len())` points. `options` (`PolygonOptions`): `flat_tol` and `rel_tol` above 0, `max_depth` 1 to 48 and `max_leaves` at least 1. `PolygonOptions::default()` gives the defaults.  
**Result:** A `PolygonResult` with `f_ab` (the view factor from `a` to `b`, from 0 to 1, no unit), `f_ba` (`f_ab` times the area of `a`, divided by the area of `b`), `area_a` and `area_b` (in the square of the length unit) and `error_estimate` (an estimate of the absolute error of `f_ab`).  
**Uncertain form:** None. The inputs are many coordinates, and the function has no closed-form derivative in them. `f32` inputs use the same generic function.  
**It fails when:** `Error::InvalidInput` (with the name `a`, `b`, `work` or `options`) when a polygon has fewer than 3 corners, a coordinate that is not finite, an area of 0 or is not flat, when a polygon that crosses the plane of the other is not convex, when `work` is too short, or when an option is outside its range. `Error::NoValue` when the sum is not a finite number.  
**Method:** It writes the double area integral as a double line integral over the edges (Stokes' theorem). The inner integral has a closed form with a logarithm and an arc tangent. The outer integral uses Gauss-Legendre points with bisection and an error estimate.  
**Sources:** Contour-integral form of the view factor between two flat polygons (the request text for this function; no publication is named) (not read by the authors). Method: [`docs/methods/polygon.md#polygon_view_factor`](../../docs/methods/polygon.md#polygon_view_factor).
**More detail:** The fronts must face each other. A polygon that crosses the plane of the other is cut at the plane first, because the part behind the plane cannot see the other polygon. Polygons that face away from each other, or lie in one plane, give 0. Nothing between the two polygons is taken into account, so a third surface does not shade them. Far-apart polygons give an absolute error, not a relative one, because the logarithm terms cancel. Example: two unit squares at distance 1, `a = [[0,0,0],[1,0,0],[1,1,0],[0,1,0]]` and `b = [[0,0,1],[0,1,1],[1,1,1],[1,0,1]]`, with `let mut work = [[0.0; 3]; 10];` and `polygon_view_factor(&a, &b, &mut work, &PolygonOptions::<f64>::default())`, give `f_ab` equal to 0.199824895698387, the same as [parallel_rectangles](#parallel_rectangles).  
**How it fits:** Use [parallel_rectangles](#parallel_rectangles) or [perpendicular_rectangles](#perpendicular_rectangles) when a closed form covers the position; they are faster. Use [reciprocity](#reciprocity) to check the second direction.

## Spheres

Balls, and a ball that sits inside a larger ball.

### sphere_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `sphere_to_coaxial_disk_u` takes one `Measured` (value and standard deviation) for each of `r`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a sphere and a coaxial disk.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/sphere_views.md#sphere_to_coaxial_disk`](../../docs/methods/sphere_views.md#sphere_to_coaxial_disk).
**More detail:** A sphere sees a surface with the fraction of the [solid angle](https://en.wikipedia.org/wiki/Solid_angle) that the surface fills at the sphere centre, divided by 4 pi. The radius of the sphere does not count, but the sphere must not cut the plane of the disk. With R = r/h, the result is (1 - 1 / sqrt(1 + R^2)) / 2. The code writes the same value as x^2 / (s (1 + s)) / 2 with s = sqrt(1 + x^2), so a small disk keeps its digits (F is then close to R^2 / 4). A disk of radius 1 at distance 1 gives 0.146446609406726.  
**How it fits:** Use [element_to_coaxial_disk](#element_to_coaxial_disk) when the source is a small flat patch. Use [sphere_to_rectangle_corner](#sphere_to_rectangle_corner) when the target is a rectangle.

### sphere_to_rectangle_corner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `sphere_to_rectangle_corner_u` takes one `Measured` (value and standard deviation) for each of `a`, `b`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/sphere_views.md#sphere_to_rectangle_corner`](../../docs/methods/sphere_views.md#sphere_to_rectangle_corner).
**More detail:** The rule is the same as for [sphere_to_coaxial_disk](#sphere_to_coaxial_disk): the [solid angle](https://en.wikipedia.org/wiki/Solid_angle) of the rectangle at the sphere centre, divided by 4 pi. With X = a/h and Y = b/h, the result is atan(X Y / sqrt(1 + X^2 + Y^2)) / (4 pi), with an [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). A unit square at distance 1 gives exactly 1/24. Four such squares around the foot of the normal make a 2 by 2 square under the sphere centre, with 4/24 = 1/6.  
**How it fits:** Use [sphere_to_coaxial_disk](#sphere_to_coaxial_disk) for a round target. Use [element_to_parallel_rectangle](#element_to_parallel_rectangle) for a small patch instead of a sphere.

### concentric_spheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.  
**Uncertain form:** `concentric_spheres_u` takes one `Measured` (value and standard deviation) for each of `r_inner`, `r_outer`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/sphere_views.md#concentric_spheres`](../../docs/methods/sphere_views.md#concentric_spheres).
**More detail:** The inner sphere sees only the outer sphere, so its view factor to the outer sphere is 1. [reciprocity](https://en.wikipedia.org/wiki/View_factor) with the sphere areas then gives F = (r_inner / r_outer)^2 for the other direction. The code computes t = r_inner / r_outer and then t * t. The rest of the outer sphere's view, 1 - F, lands on the outer sphere itself. Radii 1 and 2 give 0.25.  
**How it fits:** Use [reciprocity](#reciprocity) for other area pairs and [summation_remainder](#summation_remainder) for the share that is left. Use [concentric_cylinders](#concentric_cylinders) for long pipes.

### sphere_to_triangle

**In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? Give the three corners relative to the ball centre.

**Inputs:** `p0`, `p1`, `p2` (length, one unit): the three corners `x`, `y`, `z`, all finite and not on one line. For the corners (2, 0, 0), (2, 1, 0), (2, 0, 1) the result is 0.008860.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** None. The core has no uncertain form for this function, so there is no `_u` call and no COBOL record with a standard deviation.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the solid angle of a triangle (the formula of Van Oosterom and Strackee).
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/sphere_views.md#sphere_to_triangle`](../../docs/methods/sphere_views.md#sphere_to_triangle).

### polygon_view_factor

**In plain words:** How much of the radiation that leaves one flat polygon lands on another flat polygon, in any position? Give the corners of each polygon in order; the front side is the side from which the corners run counterclockwise.

**Inputs:** `a`, `b` (length, one unit): the corners `x`, `y`, `z` of each polygon in order, at least 3, flat, not on one line. `flat_tol`, `rel_tol`: tolerances above 0 (default 1e-8 and 1e-10; 1e-4 and 1e-5 for `f32`). `max_depth` 1 to 48 (default 40). `max_leaves` at least 1 (default 2048). The unit squares (0,0,0), (1,0,0), (1,1,0), (0,1,0) and (0,1,1), (1,1,1), (1,0,1), (0,0,1) give 0.199825.  
**Result:** `F_ab`, `F_ba`, the area of `a`, the area of `b` and an error estimate. The view factors are numbers from 0 to 1 with no unit.  
**Uncertain form:** None. The inputs are corner coordinates and there is no closed-form derivative in them.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when a sum is not finite.  
**Method:** It integrates around the edges of both polygons (Stokes' theorem) with an adaptive Gauss-Legendre rule. A polygon that crosses the plane of the other is cut at that plane.

## Strips and tubes (2D)

Shapes that are very long and have the same cross-section along their length, so you can draw them as flat pictures.

### crossed_strings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `crossed_strings_u` takes one `Measured` (value and standard deviation) for each of `crossed`, `uncrossed`, `w1`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` when an input is not a finite number greater than 0. `Error::NoValue` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite.  
**Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.  
**Sources:** Radiative Transfer (not read by the authors), Thermal Radiation Heat Transfer (not read by the authors). Method: [`docs/methods/strips_2d.md#crossed_strings`](../../docs/methods/strips_2d.md#crossed_strings).
**More detail:** Imagine strings pulled tight between the ends of the two strips. Two of them cross and two do not. The rule of [Hottel](https://en.wikipedia.org/wiki/Hoyt_C._Hottel) says F = (crossed - uncrossed) / (2 w1), where `crossed` and `uncrossed` are the sums of the two lengths in each pair. The strips are very long, so the picture is flat (2D). A crossed length of 2, an uncrossed length of 1 and a width of 1 give 0.5.  
**How it fits:** [parallel_strips_offset](#parallel_strips_offset) applies this rule to strips that you describe by size and position. [parallel_strips](#parallel_strips) is the case of equal strips that face each other.

### parallel_strips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `parallel_strips_u` takes one `Measured` (value and standard deviation) for each of `w`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal, directly opposed strips.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/strips_2d.md#parallel_strips`](../../docs/methods/strips_2d.md#parallel_strips).
**More detail:** Both strips have width w, they are very long and they face each other at distance h. Let H = h/w. The textbook form is sqrt(1 + H^2) - H, which loses digits for small H. The code uses the equal form 1 / (hypot(1, H) + H). When the distance equals the width, the result is sqrt(2) - 1, about 0.41421356237. A smaller gap gives a larger share.  
**How it fits:** Use [parallel_strips_offset](#parallel_strips_offset) for different widths or a sideways shift. Use [strips_common_edge](#strips_common_edge) for strips that meet at an angle.

### strips_common_edge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `strips_common_edge_u` takes one `Measured` (value and standard deviation) for each of `w1`, `w2`, `angle`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two strips with a common edge.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/strips_2d.md#strips_common_edge`](../../docs/methods/strips_2d.md#strips_common_edge).
**More detail:** The two strips are very long and share one long edge. The angle between them is in radian. The textbook form is (w1 + w2 - sqrt(w1^2 + w2^2 - 2 w1 w2 cos angle)) / (2 w1). The code uses a rearranged form with half angles that avoids [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation). Two equal strips at a right angle give 1 - sqrt(2)/2, about 0.29289321881. If you swap two unequal widths, you get the reverse direction.  
**How it fits:** Use [parallel_strips](#parallel_strips) for strips that face each other. Use [crossed_strings](#crossed_strings) when you know the string lengths of any 2D enclosure.

### parallel_strips_offset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `parallel_strips_offset_u` takes one `Measured` (value and standard deviation) for each of `w1`, `w2`, `s`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the crossed-strings rule on the four distances between the strip ends.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/strips_2d.md#parallel_strips_offset`](../../docs/methods/strips_2d.md#parallel_strips_offset).
**More detail:** Strip 1 covers 0 <= x <= w1. Strip 2 covers s <= x <= s + w2 and lies at distance h. The code finds the two crossed and the two uncrossed string lengths with `hypot`, then applies the crossed-strings rule of [Hottel](https://en.wikipedia.org/wiki/Hoyt_C._Hottel): F = (cross - uncross) / (2 w1). The shift s is measured between the starts of the strips, not their centres, and it may be negative. With equal widths 1, s = 0 and h = 1, the result is sqrt(2) - 1, the same as [parallel_strips](#parallel_strips).  
**How it fits:** It applies the rule of [crossed_strings](#crossed_strings) to four distances. Use [parallel_strips](#parallel_strips) when the strips are equal and face each other.

### parallel_cylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `parallel_cylinders_u` takes one `Measured` (value and standard deviation) for each of `r`, `d`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable. At `d = 2 r` the slope is infinite: a nominal point inside the range near that edge gives the normal result with `near_limit`; at the edge itself the output is unavailable when an input has a standard deviation above 0.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal cylinders.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/tubes_2d.md#parallel_cylinders`](../../docs/methods/tubes_2d.md#parallel_cylinders).
**More detail:** The two cylinders are very long, equal and parallel. Let X = d / (2 r). The result is F = (atan2(1, q) - 1 / (X + q)) / pi with q = sqrt((X - 1)(X + 1)). This equals the textbook form (sqrt(X^2 - 1) + asin(1/X) - X) / pi, but it keeps its digits when the cylinders nearly touch. The cylinders touch at d = 2 r, and then F = 1/2 - 1/pi.  
**How it fits:** Use [concentric_cylinders](#concentric_cylinders) for a pipe inside a pipe. Use [plane_to_tube_row](#plane_to_tube_row) for a wall in front of a row of tubes.

### concentric_cylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `concentric_cylinders_u` takes one `Measured` (value and standard deviation) for each of `r_inner`, `r_outer`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two radii.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/tubes_2d.md#concentric_cylinders`](../../docs/methods/tubes_2d.md#concentric_cylinders).
**More detail:** The inner pipe sees only the outer pipe. [reciprocity](https://en.wikipedia.org/wiki/View_factor) then gives F = r_inner / r_outer for the view from the outer pipe to the inner pipe. The rest of the outer pipe's view lands on the outer pipe itself. An outer radius that is twice the inner radius gives exactly 0.5.  
**How it fits:** [concentric_spheres](#concentric_spheres) is the same idea for balls, with the ratio squared. Use [parallel_cylinders](#parallel_cylinders) for two pipes side by side.

### plane_to_tube_row

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `plane_to_tube_row_u` takes one `Measured` (value and standard deviation) for each of `d`, `s`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable. At `s = d` the slope is infinite: a nominal point inside the range near that edge gives the normal result with `near_limit`; at the edge itself the output is unavailable when an input has a standard deviation above 0.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for one pitch of a tube row.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/tubes_2d.md#plane_to_tube_row`](../../docs/methods/tubes_2d.md#plane_to_tube_row).
**More detail:** The plane is very large and the row of tubes is parallel to it. Let x = d / s and q = sqrt((1 - x)(1 + x)). The result is F = x^2 / (1 + q) + x atan2(q, x), with an [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). The code writes 1 - q as x^2 / (1 + q), so it keeps its digits when the tubes nearly touch. Touching tubes (s = d) give exactly 1. Tubes far apart give about (pi/2)(d/s).  
**How it fits:** Use [strip_to_cylinder](#strip_to_cylinder) for a strip of the wall and one tube. Use [parallel_cylinders](#parallel_cylinders) for two tubes without a wall.

### strip_to_cylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `strip_to_cylinder_u` takes one `Measured` (value and standard deviation) for each of `r`, `b1`, `b2`, `c`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the difference of two arc tangents, divided by the width of the strip.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/tubes_2d.md#strip_to_cylinder`](../../docs/methods/tubes_2d.md#strip_to_cylinder).
**More detail:** The strip covers b1 <= x <= b2 on the plane. The pipe axis is at distance c above x = 0. With rho = r/c, p1 = b1/c and p2 = b2/c, the result is F = rho atan2(p2 - p1, 1 + p1 p2) / (p2 - p1). This is r / (b2 - b1) times the difference of two [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) values, and it also works for a wide strip. A strip from 0 to 1, a radius 1 and an axis distance 2 give atan(1/2), about 0.4636.  
**How it fits:** Use [plane_to_tube_row](#plane_to_tube_row) for a whole wall and a row of tubes. Use [parallel_strips_offset](#parallel_strips_offset) when the target is a strip.

## Differential elements

A differential element is a very small flat patch. The functions give the view factor from that patch to a larger surface.

### element_to_parallel_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `element_to_parallel_rectangle_u` takes one `Measured` (value and standard deviation) for each of `a`, `b`, `c`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a small element and a parallel rectangle.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/element_views.md#element_to_parallel_rectangle`](../../docs/methods/element_views.md#element_to_parallel_rectangle).
**More detail:** A differential element is a tiny flat patch. Its normal goes through one corner of the rectangle. With X = a/c and Y = b/c, the result is the sum of two [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) terms divided by 2 pi. A unit square at distance 1 gives 0.138531605994893. Four such rectangles around the foot of the normal give a rectangle that is centred over the patch.  
**How it fits:** Use [parallel_rectangles](#parallel_rectangles) when the source is a whole rectangle. Use [element_to_perpendicular_rectangle](#element_to_perpendicular_rectangle) for a target at a right angle.

### element_to_perpendicular_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `element_to_perpendicular_rectangle_u` takes one `Measured` (value and standard deviation) for each of `a`, `b`, `c`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/element_views.md#element_to_perpendicular_rectangle`](../../docs/methods/element_views.md#element_to_perpendicular_rectangle).
**More detail:** The patch is at the origin and its normal points along +z. The rectangle lies in the plane y = c, with one edge of length a in the plane of the patch. The textbook form loses digits when the rectangle is low (small b). The code sums two positive terms with [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions), so it stays accurate. A unit square whose near edge is 1 from the patch gives 0.0557341970025535.  
**How it fits:** Use [element_to_parallel_rectangle](#element_to_parallel_rectangle) for a target that is parallel to the patch. Use [perpendicular_rectangles](#perpendicular_rectangles) when the source is a rectangle that shares an edge with the target.

### element_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `element_to_coaxial_disk_u` takes one `Measured` (value and standard deviation) for each of `r`, `h`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/element_views.md#element_to_coaxial_disk`](../../docs/methods/element_views.md#element_to_coaxial_disk).
**More detail:** The patch faces a disk whose axis goes through the patch. With R = r/h, the result is F = R^2 / (1 + R^2). A disk that is much wider than its distance (large R) gives a value near 1. A disk with r = h gives exactly 1/2.  
**How it fits:** Use [coaxial_disks](#coaxial_disks) when the source is a whole disk. Use [sphere_to_coaxial_disk](#sphere_to_coaxial_disk) when the source is a ball.

### element_to_sphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**Uncertain form:** `element_to_sphere_u` takes one `Measured` (value and standard deviation) for each of `r`, `d`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over d.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors), A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (not read by the authors). Method: [`docs/methods/element_views.md#element_to_sphere`](../../docs/methods/element_views.md#element_to_sphere).
**More detail:** The patch faces the centre of the ball. The result is F = (r/d)^2: the square of the radius over the distance to the centre. The patch must be outside the ball (d > r). A ball of radius 1 with its centre 2 away gives 1/4.  
**How it fits:** Use [element_to_coaxial_disk](#element_to_coaxial_disk) for a flat round target. Use [concentric_spheres](#concentric_spheres) for a ball inside a ball.

## Relations

Rules that link the view factors of one closed space. They help when you know some values and need another one.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.  
**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.  
**Uncertain form:** `reciprocity_u` takes one `Measured` (value and standard deviation) for each of `f12`, `a1`, `a2`, in this order, and gives the value, the standard deviation and an optional warning. The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range. Jumps: none, so no output is unavailable.  
**It fails when:** `Error::InvalidInput` when an input is outside the range above. `Error::NoValue` when the result is greater than 1, because the three inputs do not fit one real shape.  
**Method:** It uses reciprocity: F21 equals F12 times A1 over A2.  
**Sources:** a definition or a derivation. Method: [`docs/methods/relations.md#reciprocity`](../../docs/methods/relations.md#reciprocity).
**More detail:** The rule is A1 F12 = A2 F21, so F21 = F12 A1 / A2. Use the same area unit for both surfaces. In a 2D case, use the widths of the cross sections instead of areas. If F12 is 0, the result is 0. A result above 1 by no more than rounding error is set to exactly 1. A small sphere of area 1 inside a large one of area 4 (F12 = 1) gives F21 = 0.25.  
**How it fits:** Call it after any function that gives F12 to get the other direction. Use [summation_remainder](#summation_remainder) when you need the last share of an enclosure instead.

### summation_remainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.  
**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.  
**Uncertain form:** none. `summation_remainder` takes plain numbers only.  
**It fails when:** `Error::InvalidInput` when a value in the list is outside 0 to 1. `Error::NoValue` when the sum is clearly greater than 1.  
**Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.  
**Sources:** a definition or a derivation. Method: [`docs/methods/relations.md#summation_remainder`](../../docs/methods/relations.md#summation_remainder).
**More detail:** All the view factors from one surface of a closed space add up to 1. This function adds the known values and returns 1 minus that sum. Include the surface itself when it is curved inward. An empty list gives 1. A result that is below 0 by no more than rounding error is set to exactly 0. The list [0.5, 0.25] gives 0.25.  
**How it fits:** Use it after you have found all but one view factor of a surface. Use [reciprocity](#reciprocity) when you know the reverse direction instead.

### gray_enclosure_heat_flows

**In plain words:** How much net heat leaves each wall of a closed space? Give the view factors, areas, surface properties and radiation powers of all walls.

**Inputs:** `n` (count): number of surfaces. `f` (no unit): the n by n view factors, row by row, each row sums to 1 within 2^-10. `area` (area): n values greater than 0. `emissivity` (no unit): n values greater than 0 and at most 1. `eb` (power for each area): n values, 0 or more. `work` (scratch, at least n*(n+1) values) and `q` (room for n values).  
**Result:** The net heat flow out of each surface, written into `q`, in area unit times the unit of `eb`. A positive value means that the surface loses heat. For two surfaces with `f = [0, 1, 1, 0]`, areas 1 and 1, emissivities 0.8 and 0.8 and `eb` 5.67 and 0.567 the result is 3.402 and -3.402.  
**Uncertain form:** None. The core has no uncertain form for this function, so there is no `_u` call and no COBOL record with a standard deviation.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when a pivot is zero or the result is not a finite number.  
**Method:** It solves the radiosity equations by Gaussian elimination with partial pivoting.  
**Sources:** Thermal Radiation Heat Transfer (not read by the authors). Method: [`docs/methods/relations.md#gray_enclosure_heat_flows`](../../docs/methods/relations.md#gray_enclosure_heat_flows).
**Not in every language:** every language on this page has it, the Ada page included.

## Batch functions

These functions take slices and write one result for each element. Each result has the same bits as the single-call function. They are in the Rust library only.

### concentric_spheres_batch

**In plain words:** The same as `concentric_spheres`, for many pairs of radii in one call. Use it when you have a long list of shells.

**Inputs:** `r_inner` and `r_outer`: slices of radii, and `out`: a slice of results. The three slices have the same length.  
**Result:** One result for each element: the view factor or the error of the single-call function.  
**Uncertain form:** none. `concentric_spheres_batch` takes plain numbers only.  
**It fails when:** `BatchError::LengthMismatch` when the slice lengths differ. Nothing is written then.  
**Method:** Each element runs the single-call function, in chunks of at most 64 elements.  
**Sources:** the same as `concentric_spheres`.
**More detail:** Each place in the slices is one "lane". Each lane gives the same bits, or the same error, as [concentric_spheres](#concentric_spheres) for that element. The code works in chunks of at most 64 lanes and allocates no memory. If a slice has the wrong length, the function returns a `BatchError` and writes nothing to `out`. Radii (1, 2) and (1, 4) give 0.25 and 0.0625.  
**How it fits:** It repeats [concentric_spheres](#concentric_spheres). [reciprocity_batch](#reciprocity_batch) and [two_surface_exchange_batch](#two_surface_exchange_batch) work in the same way.

### reciprocity_batch

**In plain words:** The same as `reciprocity`, for many triples in one call.

**Inputs:** `f12`, `a1` and `a2`: slices of values, and `out`: a slice of results. The four slices have the same length.  
**Result:** One result for each element: the reverse view factor or the error of the single-call function.  
**Uncertain form:** none. `reciprocity_batch` takes plain numbers only.  
**It fails when:** `BatchError::LengthMismatch` when the slice lengths differ. Nothing is written then.  
**Method:** Each element runs the single-call function, in chunks of at most 64 elements.  
**Sources:** the same as `reciprocity`.
**More detail:** Each lane gives the same bits, or the same error, as [reciprocity](#reciprocity) for that element. The code works in chunks of at most 64 lanes and allocates no memory. If a slice has the wrong length, the function returns a `BatchError` and writes nothing to `out`. The values f12 = 1, a1 = 1 and a2 = 4 give 0.25.  
**How it fits:** It repeats [reciprocity](#reciprocity). [concentric_spheres_batch](#concentric_spheres_batch) works in the same way.

### two_surface_exchange_batch

**In plain words:** The same as `two_surface_exchange`, for many cases in one call.

**Inputs:** An array of five slices (`e1`, `e2`, `a1`, `a2`, `f12`), and `out`: a slice of results. All slices have the same length.  
**Result:** One result for each element: the exchange factor or the error of the single-call function.  
**Uncertain form:** none. `two_surface_exchange_batch` takes plain numbers only.  
**It fails when:** `BatchError::LengthMismatch` when the slice lengths differ. Nothing is written then.  
**Method:** Each element runs the single-call function, in chunks of at most 64 elements.  
**Sources:** the same as `two_surface_exchange`.
**More detail:** The single-call function gives the exchange factor of two gray diffuse surfaces in a closed space: 1 / ((1 - e1)/e1 + 1/f12 + (1 - e2)/e2 * (a1/a2)). Here e1 and e2 are the [emissivities](https://en.wikipedia.org/wiki/Emissivity) and a1 and a2 are the areas. Multiply the result by sigma * a1 * (T1^4 - T2^4) to get the heat transfer (the [Stefan-Boltzmann law](https://en.wikipedia.org/wiki/Stefan%E2%80%93Boltzmann_law)). This batch function gives one factor for each lane, with the same bits or the same error. The values (1, 1, 1, 2, 0.5) give 0.5.  
**How it fits:** It repeats `two_surface_exchange`, which takes its f12 from a function such as [parallel_rectangles](#parallel_rectangles). [reciprocity_batch](#reciprocity_batch) works in the same way.

### batch_kernel

**In plain words:** It tells you which code runs the batch functions. The answer is `scalar`, `avx2`, or `neon`.

**Inputs:** None.  
**Result:** One of three texts. The text `scalar` when the `simd` feature is off. With the `simd` feature on, the text `avx2` on x86-64 when the processor has AVX2 and the `std` feature is on, the text `neon` on AArch64, and the text `scalar` otherwise (for example on x86-64 without `std`, or after `batch::force_scalar_kernel(true)`).  
**Uncertain form:** none. `batch_kernel` takes plain numbers only.  
**It fails when:** It does not fail.  
**Method:** It returns a name chosen at run time. Without the `simd` feature the name is always `scalar`. With it, the name is `scalar` when `batch::force_scalar_kernel(true)` is set, and otherwise it follows the processor as above.  
**Sources:** a definition or a derivation. Method: [`docs/methods/batch.md#batch_kernel`](../../docs/methods/batch.md#batch_kernel).
**More detail:** The batch functions run their lanes with a small piece of code called a kernel. This function gives its name: `scalar`, `avx2` or `neon`. The names `avx2` and `neon` need the cargo feature `simd` and a processor that has the matching [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions. Without the feature `simd`, the answer is `scalar`. Each lane has the same bits as the single-call function, whatever the kernel is.  
**How it fits:** Call it to see which code runs [concentric_spheres_batch](#concentric_spheres_batch), [reciprocity_batch](#reciprocity_batch) and [two_surface_exchange_batch](#two_surface_exchange_batch).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Uncertain numbers (Rust)

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains the idea with one example in each language.

In Rust, each function of `cylinder_enclosure`, `disk_pairs` and `cones` that is listed below has a form with the ending `_u`. It takes one `Measured` (value and standard deviation) for each real input, in the order of the plain function, and gives a value, a standard deviation and an optional warning. The value has the bits of the plain result. The ending `_propagate` gives the same with arrays, an optional correlation matrix and the full gradient. The plain functions do not change.

The warning `near_limit` names the first input whose value, plus or minus 2 standard deviations, leaves its range: a length reaches 0, a half angle reaches 0 or pi/2, `r_inner` reaches `r_outer` or the other way round (`r_inner` may be 0). The result is complete. None of these functions has a jump or a seam, so no output is unavailable.

- `cylinder_end_to_end_u`, `cylinder_end_to_side_u`, `cylinder_side_to_end_u`, `cylinder_side_to_self_u`: inputs `r`, `h`.
- `coaxial_cylinders_outer_to_inner_u`, `coaxial_cylinders_inner_to_outer_u`, `coaxial_cylinders_outer_to_self_u`, `coaxial_cylinders_outer_to_end_u`: inputs `r_inner`, `r_outer`, `l`.
- `coaxial_disks_u`: inputs `r1`, `r2`, `h`.
- `disk_to_coaxial_annulus_u`: inputs `r1`, `r_inner`, `r_outer`, `h`.
- `annulus_to_coaxial_disk_u`: inputs `r_inner`, `r_outer`, `r2`, `h`.
- `annulus_to_coaxial_annulus_u`: inputs `r1_inner`, `r1_outer`, `r2_inner`, `r2_outer`, `h`.
- `cone_lateral_to_base_u`, `cone_lateral_to_lateral_u`: input `half_angle`.
- `frustum_end_to_lateral_u`, `frustum_lateral_to_end_u`: inputs `r_end`, `r_other`, `h`.

The functions of `sphere_views`, `strips_2d` and `tubes_2d` have the same forms. None of them has a seam or a jump. Where the slope is infinite at the edge of a range (`d = 2 r`, `s = d`, `d = r1 + r2`), a nominal point inside the range near that edge gives the normal result with `near_limit`; at the edge itself the output is unavailable when an input has a standard deviation above 0.

- `sphere_to_coaxial_disk_u`: inputs `r`, `h`. `sphere_to_rectangle_corner_u`: inputs `a`, `b`, `h`. `concentric_spheres_u`: inputs `r_inner`, `r_outer`. `sphere_to_parallel_rectangle_offset_u`: inputs `x0`, `x1`, `y0`, `y1`, `h`. `sphere_to_coaxial_annulus_u`: inputs `r_inner`, `r_outer`, `h`.
- `crossed_strings_u`: inputs `crossed`, `uncrossed`, `w1`. `parallel_strips_u`: inputs `w`, `h`. `strips_common_edge_u`: inputs `w1`, `w2`, `angle`. `parallel_strips_offset_u`: inputs `w1`, `w2`, `s`, `h`.
- `parallel_cylinders_u`: inputs `r`, `d`. `concentric_cylinders_u`: inputs `r_inner`, `r_outer`. `plane_to_tube_row_u`: inputs `d`, `s`. `strip_to_cylinder_u`: inputs `r`, `b1`, `b2`, `c`. `parallel_cylinders_unequal_u`: inputs `r1`, `r2`, `d`.

## Uncertain numbers (Go)

In Go, each function above has a form with the ending `U` and a form with the ending `Propagate`. They follow the Rust forms `_u` and `_propagate`. The call `FU(Measured{a, ua}, Measured{b, ub})` replaces `F(a, b)`. The `Result` has `Value`, `StdDev`, `Gradient`, `Warning` and `Err`. The value has the bits of the plain result. Plain Go calls do not change. The page [docs/go.md](../go.md) shows the plain call and the uncertain call side by side.

## Uncertain numbers (Ada)

In Ada, the five functions of `Tubes_2D` (`parallel_cylinders`, `concentric_cylinders`, `plane_to_tube_row`, `strip_to_cylinder` and `parallel_cylinders_unequal`) have a form with the same name. It takes one `Measured` (`Value`, `Std_Dev`) for each input, in the order of the plain call, and gives an `Uncertain_Result` with `Value`, `Std_Dev`, `Gradient` and `Note`. The value has the bits of the plain result. Plain Ada calls do not change. The page [docs/ada.md](../ada.md) shows the plain call and the uncertain call side by side.

## Uncertain numbers (Fortran)

In Fortran, the module `ricemath_viewfactor_uncertain` gives a generic interface with the name of each double precision function above that has an uncertain form in the core. It takes one `measured` (`value`, `std_dev`) for each input, in the order of the plain call, and gives a `measured_out` with `value`, `std_dev`, `gradient` and `note`. An optional last argument takes the correlation matrix. The value has the bits of the plain result. Plain Fortran calls do not change. The page [fortran/README.md](../../fortran/README.md) shows the plain call and the uncertain call side by side.

## Uncertain numbers (COBOL)

In COBOL, the copybook `RMVFUP` has an entry for each function above that has a `_propagate` C form. The entry has the name of the function in capital letters with the ending `-U` (for example `PARALLEL-RECTANGLES-U`). You set one value and one standard deviation for each input, in the order of the plain call, and `PERFORM` the entry. The result is a value, a standard deviation, the gradient and a note field, with the text of the note from `RM-NOTE-TEXT-U`. The value has the bits of the plain result. Plain COBOL calls do not change. The page [cobol/README.md](../../cobol/README.md) shows the plain call first, and a later section compares it with the uncertain call.

## Uncertain numbers (JavaScript)

In JavaScript, each function above that has an uncertain form in the core accepts a record `{ value, stdDev }` in place of a number, mixed with plain numbers. The result has `value`, `stdDev`, `gradient`, `warnings` and `unavailable`. The value has the bits of the plain result. The inputs count as independent. Plain JavaScript calls do not change. The page [docs/wasm.md](../wasm.md) shows the plain call and the uncertain call side by side. `perpendicularRectanglesOffset` has no uncertain form in the core yet, and the functions with an array input (`summationRemainder`, `grayEnclosureHeatFlows`, `sphereToTriangle`) are outside the scope; they throw a clear error when a record is passed.


## Uncertain numbers (Perl)

In Perl, each function above that has an uncertain form in the core accepts a record `{ value => ..., std_dev => ... }` in place of a number, mixed with plain numbers. The result is a hash reference with `value`, `std_dev`, `gradient` and `unavailable`. The value has the bits of the plain result. The inputs count as independent. A point near a limit gives the full result and a `carp` warning with `near_limit`. See [docs/perl.md](perl.md). The function `perpendicular_rectangles_offset` has no uncertain form yet.

## Uncertain numbers (Excel)

In Excel, a cell holds one number, so the same name cannot work. Each function above that has an uncertain form in the core has a sibling with `_U` at the end, in the add-in and in the XLL. The arguments are the inputs in the same order, then one standard deviation for each input. The result is a row: value, std_dev, note. The value has the bits of the plain result. A point near a limit gives the full result and the text `near_limit` in the note cell. Plain formulas do not change. See [docs/excel.md](excel.md) and [docs/excel-xll.md](excel-xll.md).

## Uncertain numbers (MATLAB)

In MATLAB and Octave, each function above that has an uncertain form in the core accepts a scalar struct with the fields `value` and `std_dev` in place of a number, mixed with plain numbers. The result is a struct with `value`, `std_dev`, `gradient` and `unavailable`. The value has the bits of the plain result. The inputs count as independent. A point near a limit gives the full result and a warning with the identifier `ricemath:viewfactor:near_limit`. An array of structs gives an error. Plain MATLAB calls do not change. See [docs/matlab.md](../matlab.md). The function `perpendicular_rectangles_offset` has no uncertain form yet.

## Uncertain numbers (Python)

In Python, each function above that has a `_propagate` C form accepts objects with the attributes `nominal` and `std_dev` in place of numbers, mixed with plain numbers. The result has the bits of the plain result as its value, and also `std_dev` and `gradient`. One input used in two calls keeps its correlation. Plain Python calls do not change. The page [docs/python.md](../python.md) shows the plain call first, and a later section compares it with the uncertain call.

## Uncertain numbers (R)

In R, each function above that has a `_propagate` C form accepts objects of the S3 class `uncertain` in place of numbers, mixed with plain numbers. The result is an `uncertain` object. A nominal value near a limit gives a warning of class `viewfactor_near_limit`. Plain R calls do not change. The page [r/README.md](../../r/README.md) shows the plain call first, and a later section compares it with the uncertain call.

## Uncertain numbers (Java)

In Java, each function above that has a `_propagate` C form has an overload with the same name that takes one `Measured` (`value`, `stdDev`) for each input, in the order of the plain call, and gives a `MeasuredResult` with `value()`, `stdDev()`, `gradient()`, `warnings()` and `isAvailable()`. The value has the bits of the plain result. A `Propagate` method takes arrays and a correlation matrix. Plain Java calls do not change. The page [java/README.md](../../java/README.md) shows the plain call first, and a later section compares it with the uncertain call. `perpendicularRectanglesOffset` has no uncertain form in the core yet.
