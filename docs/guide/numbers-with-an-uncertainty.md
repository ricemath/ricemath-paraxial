# Use numbers with an uncertainty

Use this page when your inputs are measured and you want to know how sure the result is. The
whole library works without it. Read the other guides first if you only need plain numbers.

## When to use it

Use it when each input has a measured spread, such as a focal length of 0.100 m, give or take
0.001 m. The result then comes with its own spread.

`std_dev` is the standard deviation of a measured number. It has the unit of the number. For a
temperature it is a difference. A `std_dev` of 0 means the input is exact. A `std_dev` that is
negative, infinite or not a number gives an error that names `std_dev`.

## The type is shared

The measured-value types (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are the shared types of `ricemath-core`, the same in each ricemath library; `ricemath_paraxial::uncertain` exports them again at the same paths, with `Fraction` for `Measured::from_fraction`. A measured value made with `ricemath-core` goes into a `_u` function with no conversion.

## Without uncertainty nothing changes

The plain call has the same signature, the same type, the same error messages and the same
result bits as before. It is no slower. There is no new argument and nothing more to install.
You do not need an uncertainty type to use the library.

## The same call with an uncertainty

To change a plain call, give one measured number (value and `std_dev`) for each input, in the
order of the plain function. The value of the result has the same bits as the plain result.
The example uses `thin_lens`, with a focal length of 0.1 m and a `std_dev` of 0.001 m.

### Rust

| Plain | With uncertainty |
| --- | --- |
| `thin_lens(0.1_f64)?` | `thin_lens_u(Measured::new(0.1_f64, 0.001)?)?` |

```rust
use ricemath_paraxial::thin_lens;
use ricemath_paraxial::matrix::thin_lens_u;
use ricemath_paraxial::uncertain::Measured;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plain = thin_lens(0.1_f64)?;
    let m = thin_lens_u(Measured::new(0.1_f64, 0.001)?)?;
    let c = m[2]?;
    println!("plain c: {}", plain.c);
    println!("uncertain c: {} +/- {}", c.value, c.std_dev);
    println!("same bits: {}", plain.c.to_bits() == c.value.to_bits());
    Ok(())
}
```

```text
plain c: -10
uncertain c: -10 +/- 0.09999999999999998
same bits: true
```

### Other languages

| Language | Plain | With uncertainty |
| --- | --- | --- |
| Python | `rp.thin_lens(0.1)` | `rp.thin_lens(Measured(0.1, 0.001))` |
| JavaScript | `m.f64.thinLensImage(0.1, 0.3)` | `m.f64.thinLensImage({ value: 0.1, stdDev: 0.001 }, 0.3)` |
| Perl | `thin_lens(0.1)` | `thin_lens({ value => 0.1, std_dev => 0.001 })` |
| MATLAB | `ricemath.paraxial.thin_lens(0.1)` | `ricemath.paraxial.thin_lens(struct('value', 0.1, 'std_dev', 0.001))` |
| Java | `Paraxial.thinLensImage(0.1, 0.2)` | `Paraxial.thinLensImage(new Measured(0.1, 0.001), new Measured(0.2, 0.002))` |
| C# | `Paraxial.ThinLensImage(0.1, 0.2)` | `Paraxial.ThinLensImage(new Measured(0.1, 0.001), new Measured(0.2, 0.002))` |
| Go | `paraxial.RayleighRange(w, l, n)` | `paraxial.RayleighRangeU(paraxial.Measured[float64]{Value: w, StdDev: u}, paraxial.Exact(l), paraxial.Exact(n))` |
| Excel | `=PARAXIAL.RAYLEIGH_RANGE(0.001, 0.0000006328, 1)` | `=PARAXIAL.RAYLEIGH_RANGE_U(0.001, 0.0000006328, 1, 0.00001, 0.000000001, 0)` |

For JavaScript, Perl and MATLAB, the inputs count as independent. Use the gradient and your own
correlation when two inputs share a source. The page of each language has the complete,
tested example with its output.

## How the spread is found

The variance of a result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` are
the partial derivatives, `u` the standard deviations and `r` the correlation matrix. Without a
matrix, the inputs count as independent (`r` is the identity). The method is first order: it
uses the slope at the nominal point and is right when the spread is small.

## Correlated inputs

When two inputs share a source, give the correlation matrix to the `propagate` form of the
function (in Java and C#, the `Propagate` method of `ParaxialUncertain`). Two inputs with a
correlation of 1 and equal spread add their effects. Independent inputs add in quadrature.

## A warning near a limit

When the nominal value plus or minus 2 standard deviations of an input leaves its range, you
get the full result and a `near_limit` warning that names the input. It is not a failure.
A nominal value outside the range is an error, as in the plain call.

| Language | How the warning looks |
| --- | --- |
| Rust | `Uncertain.warning` holds `near_limit: <input>` |
| Python | a `NearLimitWarning` |
| JavaScript | a `nearLimit` list in the result |
| Perl | a `near_limit` list, also written with `carp` |
| MATLAB | a warning with the identifier `ricemath:paraxial:near_limit` |
| Java | `Propagated.warnings()` |
| C# | `Propagated.Warnings`, shown by `ToString()` |
| Ada | `near_limit: <input name>` |

Near a corner of the formula (a place where the formula changes), the larger +/- is given.

## An output that is unavailable

Near a jump of the formula, one output may have no sound `+/-`. That output is unavailable,
with the reason. The other outputs are normal. If no output is left, you get an error. What to
do then: move the nominal point away from the jump, or reduce the `std_dev` of the input that
decides the branch.

## Limits

The method is first order. A large spread, or a result that is very curved near the nominal
point, can make the `+/-` too small. For these, repeat the plain call at the ends of the range
of each input.

See [the list of functions](../pages/functions.md#numbers-with-an-uncertainty) for the
uncertain form of each function.
