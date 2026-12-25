# Methods of the functions of `uncertain`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/uncertain.rs`.

## Measured::new

`pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError>`

A value with a standard deviation (in the unit of the value).

### Errors

[`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN. The value
is not checked here: the function that receives it checks its range.

Kind: definition. No outside source: a definition or a derivation in this section.

## Measured::exact

`pub fn exact(value: T) -> Self`

An exact value (standard deviation 0).

Kind: definition. No outside source: a definition or a derivation in this section.

## Measured accessors

`pub fn value(&self) -> T`

The nominal value.

`pub fn std_dev(&self) -> T`

The standard deviation.

Kind: definition. No outside source: a definition or a derivation in this section.
