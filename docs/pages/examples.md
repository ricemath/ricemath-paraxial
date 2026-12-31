# Worked examples

Each example answers one daily design question with a lens, a laser beam, a cavity or a ray trace.

## Find the image of an object 0.3 m from a 0.1 m lens

A thin lens has a focal length of 0.1 m. The object stands 0.3 m in front of the lens. All lengths are in metres.

Rust:

```rust
use ricemath_paraxial::thin_lens_image;
let image = thin_lens_image(0.1_f64, 0.3)?; // focal length m, object distance m
let report = format!(
"image distance = {:.3} m\nmagnification = {:.3}",
image.distance, image.magnification
);
Ok(report)
```

Python:

```python
import ricemath_paraxial as rp

image = rp.thin_lens_image(0.1, 0.3)  # focal length m, object distance m
report = f"image distance = {image.distance:.3f} m\nmagnification = {image.magnification:.3f}"
print(report)
```

The program prints:

```text
image distance = 0.150 m
magnification = -0.500
```

The image forms 0.15 m behind the lens. It is inverted and half the size of the object.

## Find the spot size of a 532 nm laser beam 1 m from its waist

A green laser has a waist radius of 0.5 mm and a vacuum wavelength of 532 nm. The spot is checked 1 m from the waist in air. Lengths are in metres; the spot radius is printed in millimetres.

Rust:

```rust
use ricemath_paraxial::{beam_radius, rayleigh_range};
let (w0, wavelength, z) = (0.0005_f64, 532e-9, 1.0); // waist radius m, vacuum wavelength m, distance m
let zr = rayleigh_range(w0, wavelength, 1.0)?; // refractive index 1 (air)
let w = beam_radius(w0, zr, z)?;
let report = format!(
"Rayleigh range = {:.3} m\nspot radius at 1 m = {:.3} mm",
zr,
w * 1000.0
);
Ok(report)
```

Python:

```python
import ricemath_paraxial as rp

w0, wavelength, z = 0.0005, 532e-9, 1.0  # waist radius m, vacuum wavelength m, distance m
zr = rp.rayleigh_range(w0, wavelength, 1.0)  # refractive index 1 (air)
w = rp.beam_radius(w0, zr, z)
print(f"Rayleigh range = {zr:.3f} m\nspot radius at 1 m = {w * 1000:.3f} mm")
```

The program prints:

```text
Rayleigh range = 1.476 m
spot radius at 1 m = 0.604 mm
```

The beam radius grows from 0.5 mm to about 0.6 mm in 1 m. A spot 1 m away is about 20 % wider than the waist.

## Check that a two-mirror cavity is stable

Two mirrors have a radius of 2 m each and stand 0.2 m apart. The mirror curvature is 0.5 1/m. The stability product is g1 times g2.

Rust:

```rust
use ricemath_paraxial::g_parameter;
let (length, curvature) = (0.2_f64, 0.5); // m, 1/m (radius 2 m)
let g1 = g_parameter(length, curvature)?;
let g2 = g_parameter(length, curvature)?;
let product = g1 * g2;
let report = format!(
"g1 = {g1:.3}, g2 = {g2:.3}\ng1 * g2 = {product:.3}, stable = {}",
(0.0..=1.0).contains(&product)
);
Ok(report)
```

Python:

```python
import ricemath_paraxial as rp

length, curvature = 0.2, 0.5  # m, 1/m (radius 2 m)
g1 = rp.g_parameter(length, curvature)
g2 = rp.g_parameter(length, curvature)
product = g1 * g2
print(f"g1 = {g1:.3f}, g2 = {g2:.3f}\ng1 * g2 = {product:.3f}, stable = {str(0.0 <= product <= 1.0).lower()}")
```

The program prints:

```text
g1 = 0.900, g2 = 0.900
g1 * g2 = 0.810, stable = true
```

A product between 0 and 1 means the beam stays inside the cavity. This cavity is stable.

## Trace a ray through a lens and 0.1 m of air

A thin lens has a focal length of 0.2 m. A ray enters 1 mm above the axis, parallel to it. The ray then crosses 0.1 m of air. Lengths are in metres; the height is printed in millimetres.

Rust:

```rust
use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
let focal_length = 0.2_f64; // m
let system = system_matrix(&[thin_lens(focal_length)?, propagation(0.1)?])?;
let out = trace_ray(system, Ray::new(0.001, 0.0))?; // height m, slope rad
let report = format!(
"height = {:.4} mm\nslope = {:.4} rad",
out.height * 1000.0,
out.slope
);
Ok(report)
```

Python:

```python
import ricemath_paraxial as rp

system = rp.system_matrix([rp.thin_lens(0.2), rp.propagation(0.1)])  # lens first, then air
out = rp.trace_ray(system, rp.Ray(height=0.001, slope=0.0))  # height m, slope rad
print(f"height = {out.height * 1000:.4f} mm\nslope = {out.slope:.4f} rad")
```

The program prints:

```text
height = 0.5000 mm
slope = -0.0050 rad
```

The ray bends toward the axis. It is 0.5 mm from the axis here and crosses it 0.2 m beyond the lens.
