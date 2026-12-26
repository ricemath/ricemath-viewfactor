# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

Use this page when your inputs come from measurements and you want to know how much the view factor can change because of them. If you only need the view factor for numbers that you know, you do not need this page. Start with the [function guide](index.md).

In Rust, the type `Measured` is shared by the ricemath libraries. It is the type of the crate `ricemath-core` (`ricemath_core::measured`), so a measured value of another ricemath library goes into a `_u` function with no conversion.

## When to use it, and what `std_dev` means

Each measured number has a value and a standard deviation, `std_dev`. The standard deviation tells how far the true value is likely to be from the value you give. About two in three measurements fall within one standard deviation. A `std_dev` has the unit of its number. For a temperature it is a difference. A `std_dev` of 0 means that the number is exact.

The call gives the same value as the plain call. It also gives the standard deviation of the result, written `+/-`. A `std_dev` that is negative, infinite or not a number is an error, and the error names `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type, its error messages and its speed. It has no new argument. You install nothing more. A program that never uses a measured number never meets any of this.

## One example in each language

The example is `parallel_rectangles`, two equal rectangles that face each other. Each side is 1, with a `std_dev` of 0.01. They are 1 apart, and that distance is exact. To go from the plain call to the uncertain call, give one measured number for each input, in the order of the plain call.

### Rust

Plain call:

```rust,ignore
use ricemath_viewfactor::parallel_rectangles;

fn main() {
    let f = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    println!("plain: {f:.6}");
}
```

Uncertain call:

```rust,ignore
use ricemath_viewfactor::rectangle_pairs::parallel_rectangles_u;
use ricemath_viewfactor::uncertain::Measured;

fn main() {
    let side = Measured::new(1.0_f64, 0.01).unwrap();
    let r = parallel_rectangles_u(side, side, Measured::exact(1.0)).unwrap();
    println!("uncertain: {:.6} +/- {:.6}", r.value, r.std_dev);
}
```

The programs print:

```text
plain: 0.199825
uncertain: 0.199825 +/- 0.001858
```

### Java

Plain call and uncertain call, side by side in one program. This is the program of the [Java page](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md).

```java
double plain = ViewFactor.parallelRectangles(1.0, 1.0, 1.0);
MeasuredResult r = ViewFactor.parallelRectangles(
        new Measured(1.0, 0.01), new Measured(1.0, 0.01), Measured.exact(1.0));
```

```text
plain: 0.199825
uncertain: 0.199825 +- 0.001858
```

### JavaScript

The inputs count as independent. A plain number counts as exact.

```js
// Plain call: a number.
const f = f64.parallelRectangles(1, 1, 1);
// Uncertain call: a record { value, stdDev } for each measured number.
const g = f64.parallelRectangles({ value: 1, stdDev: 0.01 }, { value: 1, stdDev: 0.01 }, 1);
// g.value is the same number as f. g.stdDev is 0.001858 (to 4 digits).
```

### Python, R, Perl, MATLAB, Go, Ada, Fortran, COBOL and Excel

Each language page shows the plain call first and the uncertain call in a later section. The names are the same as in the plain call. Go ends the name with `U`, COBOL with `-U`, and Excel with `_U`. In Perl and MATLAB the inputs count as independent, as in JavaScript. See the [function list](../pages/functions.md).

## A warning

When the value of an input, plus or minus 2 standard deviations, leaves the range of that input, you get the full result and a warning `near_limit` that names the input. It is not a failure. Here a side of 1 with a `std_dev` of 0.6 is close to 0:

```text
0.199825 +/- 0.078830 (warning: near_limit: a)
```

In Rust the warning is the field `warning`. In Java it is in `warnings()`. In JavaScript it is in `warnings`. A value that is outside the range is an error, as in the plain call.

## Near a corner

Some functions use a different formula on each side of a point. Near that point the result can bend (a corner) or step (a jump). At a corner the library gives the larger `+/-` of the two sides, plus the size of the bend, with the warning `near_limit`. The functions of this library have no jump today. Where a corner has a step of 0, you get the normal result.

## An output that is unavailable

At a jump no correct `+/-` exists. That output is unavailable, and the result gives the reason. The other outputs are normal. A function with one output gives an error with the reason. In that case, move the nominal value away from the jump, or give a smaller `std_dev`. At the edge of a range where the slope is infinite, for example `d = 2 r` in `parallel_cylinders`, the output is unavailable when an input has a `std_dev` above 0.

## Correlated inputs

By default the inputs count as independent. If two inputs move together, give a correlation matrix to the `_propagate` form of the call (Rust, Go, Python, R, Java). The variance is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, where `g` is the partial derivatives, `u` the standard deviations and `r` the correlation matrix. With no matrix, `r` is the identity matrix.

## The method is first order

The `+/-` uses the slope of the function at the value you give. It is exact for a function that is a straight line, and a good guide when the `std_dev` is small against the size of the changes of the function. For a large `std_dev` the true spread can differ. Then use many calls of the plain function with random inputs.

## Release notes

- **Unreleased:** new page. It explains numbers with an uncertainty. Plain calls do not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
