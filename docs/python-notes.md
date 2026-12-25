# pyrmathparaxial: notes for Python users

## Number types

Give numbers as `float` or `int`.
A function such as `thin_lens` calculates in f64.
Its `_f32` form, `thin_lens_f32`, rounds the inputs to f32 and calculates in f32.
Both forms return the same Python types.

```python
import pyrmathparaxial as rp

print(rp.thin_lens(2).c)
print(rp.thin_lens_f32(2.0).c)
```

## Structured values

The result types are frozen dataclasses, for example `RayMatrix` and `Ray`.
You cannot change their fields.

```python
import dataclasses

import pyrmathparaxial as rp

ray = rp.Ray(height=0.002, slope=0.0)
print(dataclasses.astuple(rp.trace_ray(rp.propagation(0.1), ray)))
```

## Sequences and buffers

`system_matrix` takes a sequence of `RayMatrix` values, in the order that light meets them.
It also takes `bytes` or a C-contiguous buffer, for example `array.array` or `memoryview`.
The buffer items must have the type `d` (`f` for `system_matrix_f32`) or `B`.
Each matrix uses four items, and one call takes at most 64 matrices.

```python
from array import array

import pyrmathparaxial as rp

# Two matrices, each as a, b, c, d.
data = array("d", [1.0, 0.0, -10.0, 1.0, 1.0, 0.1, 0.0, 1.0])
print(rp.system_matrix(data))
```

## NaN and infinity

The functions reject NaN inputs with an exception.
Some functions also reject infinity, for example `propagation`, `thin_lens` and `curved_mirror`.
Give a flat mirror as curvature 0, not as an infinite radius.

```python
import math

import pyrmathparaxial as rp

try:
    rp.propagation(math.inf)
except rp.InvalidInputError as error:
    print(error.name)
```

## Exceptions

Each failed calculation raises a subclass of `ParaxialError`.
The low byte of `status` is the C status kind.

| C kind | Rust error | Python exception |
|---|---|---|
| 1 | `Error::InvalidInput` | `InvalidInputError`, also a `ValueError` |
| 2 | `Error::NoValue` | `NoValueError`, also an `ArithmeticError` |
| 3 | none (null pointer) | `NullPointerError` |
| 4 | none (caught panic) | `PanicError` |
| 5 | other variants | `UnknownError` |

The exception has the fields `name`, `reason` and `position`.
A wrong argument type can raise a standard exception, for example `TypeError`.

```python
import pyrmathparaxial as rp

try:
    # An object at the focal point has its image at infinity.
    rp.thin_lens_image(0.1, 0.1)
except rp.NoValueError as error:
    print(error.kind_name, error.reason)
```

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.

```python
import pyrmathparaxial as rp

print(rp.rayleigh_range(waist_radius=1e-3, wavelength=633e-9, index=1.0))
```

## Threads and the GIL

The pyo3 module releases the GIL while the Rust code calculates.
The `ctypes` layer also releases the GIL during each C call.
Do not change an input sequence while a call reads it.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library; the pyo3 module file carries the C functions, and the `ctypes` layer loads that file when it finds no other library.
Free-threaded Python (3.14t) cannot use the abi3 wheels, so its wheels build with `--no-default-features --features free-threaded`, and the module declares that it does not need the GIL.
The workflow `wheels.yml` stores both as artifacts named `extra-...`, and the publish job does not take them.

## pyo3 module or ctypes layer

The package uses the compiled pyo3 module `pyrmathparaxial._native_pyo3`.
It uses the `ctypes` layer only when that module does not import.
Both have the same function names, signatures and exception class names.
This code shows which one is in use:

```python
import pyrmathparaxial as rp

print("ctypes" if rp._backend is None else rp._backend.__name__)
```

## Differences from the Rust API

- Rust functions are generic over the float type. Python has two names, with and without `_f32`.
- Rust functions return a `Result`. Python functions return the value or raise an exception.
- `mirror_spot_radii` and `mode_matching_distances` return a tuple of two floats.
- `system_matrix` takes at most 64 matrices.
- Seven Rust functions have no Python form. The [API document](python.md) names them.

Use one length unit for all lengths, and give angles in radians.

## Equal results

Python does no optics arithmetic.
The tests compare the Python result bits with the Rust result bits.
