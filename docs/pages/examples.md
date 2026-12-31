# Worked examples

These examples show how to calculate view factors for common shapes.

## Find the share between two facing square walls

Two square walls each have sides of 1 m. They face each other across a 1 m gap. Find the reverse factor and the share for each of four equal side faces in a cube.

```rust
use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};

let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
let side = summation_remainder(&[f12]).unwrap() / 4.0;
println!("F12 = {f12:.6}");
println!("F21 = {f21:.6}");
println!("each side face = {side:.6}");
```

```python
import pyrmathviewfactor as vf

f12 = vf.parallel_rectangles(1.0, 1.0, 1.0)
f21 = vf.reciprocity(f12, 1.0, 1.0)
side = vf.summation_remainder([f12]) / 4.0
print(f"F12 = {f12:.6f}")
print(f"F21 = {f21:.6f}")
print(f"each side face = {side:.6f}")
```

The program prints:

```text
F12 = 0.199825
F21 = 0.199825
each side face = 0.200044
```

Each facing wall sends about 0.199825 of its radiation to the opposite wall. Each side face receives about 0.200044.

## Estimate view between two long parallel strips

Two infinitely long strips have width 1 m. Their parallel planes are 1 m apart.

```rust
use ricemath_viewfactor::parallel_strips;

let factor = parallel_strips(1.0_f64, 1.0).unwrap();
println!("F12 = {factor:.6}");
```

```python
import pyrmathviewfactor as vf

factor = vf.parallel_strips(1.0, 1.0)
print(f"F12 = {factor:.6f}")
```

The program prints:

```text
F12 = 0.414214
```

About 0.414214 of the radiation leaving one strip reaches the other.

## Split radiation inside a closed cylinder

A closed cylinder has radius 1 m and height 1 m. Find how much radiation from one end reaches the opposite end and the side.

```rust
use ricemath_viewfactor::{cylinder_end_to_end, cylinder_end_to_side};

let end = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
let side = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
println!("opposite end = {end:.6}");
println!("cylinder side = {side:.6}");
```

```python
import pyrmathviewfactor as vf

end = vf.cylinder_end_to_end(1.0, 1.0)
side = vf.cylinder_end_to_side(1.0, 1.0)
print(f"opposite end = {end:.6f}")
print(f"cylinder side = {side:.6f}")
```

The program prints:

```text
opposite end = 0.381966
cylinder side = 0.618034
```

The end sends about 0.381966 of its radiation to the opposite end and the rest to the side.
