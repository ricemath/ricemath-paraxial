# Methods: uncertain

## Measured

`Measured::new(value, std_dev)`, `Measured::exact(value)`, `Measured::value()` and
`Measured::std_dev()` build and read a pair (value, standard deviation). The two numbers have the
same unit.

**Definition.** A `Measured` is the pair (v, s): a nominal value v and its standard deviation s, with
s >= 0. `new` stores both numbers and returns the error `UncertainError::BadStdDev` when s is
negative, infinite or NaN; it does not check the value. `exact` stores s = 0. `value` and `std_dev`
return the stored numbers. No function here calculates anything else. The `_u` calls that take a
`Measured` check its value against the range of the plain call.
