# Math::RiceMath::Paraxial

Calculate ray transfer matrices, lens images, Gaussian beams, and laser cavities.
This Perl module calls the RiceMath C library with FFI::Platypus.

Get a native C archive for your platform from
[the releases page](https://github.com/ricemath/ricemath-paraxial/releases).
Extract the archive. Set `RICEMATH_PARAXIAL_LIB` to the full library path.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

Install the Perl module:

```sh
cpanm Math::RiceMath::Paraxial
```

Calculate the image of an object at twice the focal length:

```perl
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thin_lens_image);
my $image = thin_lens_image(0.1, 0.2);
printf "Image distance: %.3f m\n", $image->{distance};
```

See [the Perl guide](https://github.com/ricemath/ricemath-paraxial/blob/HEAD/docs/perl.md)
for the API and conventions.

License: MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.
