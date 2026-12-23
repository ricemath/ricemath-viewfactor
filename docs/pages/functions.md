# ricemath-viewfactor

Radiation view factors for a person who needs the number and not the theory. Each function below answers one question about heat that travels between two shapes.

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

## In plain words

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

## Words to know

- **Radiation:** Heat that travels as light does, with no air or contact needed. A hot oven wall warms a pot this way.
- **Surface:** One part of the boundary of a space, such as a wall, a plate or a pipe.
- **View factor:** The share of the radiation that leaves one surface and lands straight on another surface. It is a number from 0 to 1. Other names are configuration factor and shape factor.
- **Enclosure:** A closed space whose walls all see each other. The view factors from one wall to all walls add up to 1.
- **Summation rule:** The rule that all view factors from one surface of an enclosure add up to 1.
- **Reciprocity:** The rule that links the two directions between two surfaces: area 1 times F12 equals area 2 times F21.
- **Differential element:** A very small flat patch of a surface, so small that you can treat it as a point.
- **Coaxial:** Having the same centre line (axis).
- **Disk:** A flat round plate.
- **Annulus:** A flat ring: a disk with a round hole in the middle.
- **Cylinder:** A round tube or can. A closed cylinder has a flat end at each side.
- **Concentric:** Having the same centre.
- **Strip:** A flat surface that is very long in one direction, so its ends do not matter.
- **2D (two-dimensional):** A shape that has the same cross-section along its whole length, so you can draw it as a flat picture.
- **Crossed strings:** A method of Hottel. You stretch strings between the ends of two strips and use their lengths to find the view factor.
- **Pitch:** The distance between the centres of two next tubes in a row.
- **Radian:** A unit of angle. A half turn is about 3.14159 radian (pi).
- **Closed form:** A formula that gives the answer in one step, with no repeat loop.

Every function works for `f32` and for `f64` numbers. Angles are in radian.

## Closed cylinder

A closed can: a side wall and two flat ends.

### cylinder_end_to_end

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks of the same radius.

### cylinder_end_to_side

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: what does not reach the other end reaches the side.

### cylinder_side_to_end

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses reciprocity with the area of the side and the area of the end.

### cylinder_side_to_self

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: the side sees itself and the two ends.

## Disks

Round flat surfaces that share one axis.

### coaxial_disks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks.

### disk_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

## Rectangles

Flat four-sided surfaces.

### parallel_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### parallel_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### perpendicular_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two rectangles with a common edge at a right angle.

## Spheres

Balls, and a ball that sits inside a larger ball.

### sphere_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a sphere and a coaxial disk.

### sphere_to_rectangle_corner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### concentric_spheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

## Strips and tubes (2D)

Shapes that are very long and have the same cross-section along their length, so you can draw them as flat pictures.

### crossed_strings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` when an input is not a finite number greater than 0. `Error::NoValue` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite.  
**Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### parallel_strips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal, directly opposed strips.

### strips_common_edge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two strips with a common edge.

### parallel_strips_offset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### parallel_cylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal cylinders.

### concentric_cylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two radii.

### plane_to_tube_row

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for one pitch of a tube row.

### strip_to_cylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the difference of two arc tangents, divided by the width of the strip.

## Differential elements

A differential element is a very small flat patch. The functions give the view factor from that patch to a larger surface.

### element_to_parallel_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a small element and a parallel rectangle.

### element_to_perpendicular_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### element_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### element_to_sphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `Error::NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over d.

## Relations

Rules that link the view factors of one closed space. They help when you know some values and need another one.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.  
**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.  
**It fails when:** `Error::InvalidInput` when an input is outside the range above. `Error::NoValue` when the result is greater than 1, because the three inputs do not fit one real shape.  
**Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### summation_remainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.  
**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.  
**It fails when:** `Error::InvalidInput` when a value in the list is outside 0 to 1. `Error::NoValue` when the sum is clearly greater than 1.  
**Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

## Batch functions

These functions take slices and write one result for each element. Each result has the same bits as the single-call function. They are in the Rust library only.

### concentric_spheres_batch

**In plain words:** The same as `concentric_spheres`, for many pairs of radii in one call. Use it when you have a long list of shells.

**Inputs:** `r_inner` and `r_outer`: slices of radii, and `out`: a slice of results. The three slices have the same length.  
**Result:** One result for each element: the view factor or the error of the single-call function.  
**It fails when:** `BatchError::LengthMismatch` when the slice lengths differ. Nothing is written then.  
**Method:** Each element runs the single-call function, in chunks of at most 64 elements.

### reciprocity_batch

**In plain words:** The same as `reciprocity`, for many triples in one call.

**Inputs:** `f12`, `a1` and `a2`: slices of values, and `out`: a slice of results. The four slices have the same length.  
**Result:** One result for each element: the reverse view factor or the error of the single-call function.  
**It fails when:** `BatchError::LengthMismatch` when the slice lengths differ. Nothing is written then.  
**Method:** Each element runs the single-call function, in chunks of at most 64 elements.

### two_surface_exchange_batch

**In plain words:** The same as `two_surface_exchange`, for many cases in one call.

**Inputs:** An array of five slices (`e1`, `e2`, `a1`, `a2`, `f12`), and `out`: a slice of results. All slices have the same length.  
**Result:** One result for each element: the exchange factor or the error of the single-call function.  
**It fails when:** `BatchError::LengthMismatch` when the slice lengths differ. Nothing is written then.  
**Method:** Each element runs the single-call function, in chunks of at most 64 elements.

### batch_kernel

**In plain words:** It tells you which code runs the batch functions. The answer is `scalar`, `avx2`, or `neon`.

**Inputs:** None.  
**Result:** The text `scalar` when the `simd` feature is off. With the `simd` feature on, the text `avx2` on x86-64 when the processor has AVX2, the text `neon` on AArch64, and the text `scalar` otherwise.  
**It fails when:** It does not fail.  
**Method:** It returns a name chosen at run time. Without the `simd` feature the name is always `scalar`. With it, the name is `scalar` when `batch::force_scalar_kernel(true)` is set, and otherwise it follows the processor as above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
