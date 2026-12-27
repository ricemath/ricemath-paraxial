# Methods: modes

Symbols: `w0` waist radius, `lambda0` vacuum wavelength, `n` index, `z` distance from the waist,
`zR = pi n w0^2 / lambda0`, `w = w0 hypot(1, z / zR)`, curvature `1 / R = (z / h) / h` with
`h = hypot(z, zR)`, Gouy phase `psi = atan2(z, zR)`, wave number `k = 2 pi n / lambda0`. The sign rule of
the phase is the one of spec/modes.yaml. The orders `l`, `m`, `p` are at most `MAX_ORDER = 10000`; `r >= 0`;
all other numbers are finite. The work is done in `f64` with `libm` and the result is converted to `T`;
a result that is not finite in `T` gives `NoValue`.

Each function of this module has a derivation from the paraxial wave equation (see
`hermite_gauss_amplitude` and `laguerre_gauss_amplitude`); no outside source is needed.

## hermite_gauss_amplitude

Calculates the complex amplitude as a pair (re, im) of `u = mag e^(i phase)` with
`mag = F_l(sqrt2 x / w) F_m(sqrt2 y / w) / w` and
`phase = -k (x^2 + y^2) / (2 R) + (l + m + 1) psi`.

Steps: `F_j(s)` is the normalised function `H_j(s) e^(-s^2/2)` with the factor `(2/pi)^(1/4) / sqrt(2^j j!)`
built by the recurrence `F_0 = (2/pi)^(1/4) e^(-s^2/2)`, `F_1 = sqrt2 s F_0`,
`F_{j+1} = sqrt(2 / (j + 1)) s F_j - sqrt(j / (j + 1)) F_{j-1}`. The Rayleigh range must be finite and `> 0`.

**Derivation.** Start from the paraxial equation `u_xx + u_yy - 2 i k u_z = 0` and the solution of
`beam_radius`, `q = z + i zR`. The equation separates, `u = X(x, z) Y(y, z)`, each with
`X_xx = 2 i k X_z`. With `X = w^(-1/2) h(s) exp(-i k x^2 / (2 q)) exp(i (l + 1/2) psi)`, `s = sqrt(2) x / w`
and `psi' = 2 / (k w^2)`, set `alpha = w'/w = Re(1/q)` and `gamma = psi' = -Im(1/q)`.
Then `s_z = -alpha s`, `s_x = sqrt(2)/w`, and the logarithmic derivative of the prefactor is
`-alpha/2 + i (l + 1/2) gamma`. On substitution, the quadratic terms cancel because `q' = 1`;
the coefficients of `h''`, `h'`, `h` are respectively `2/w^2`, `-4s/w^2`, `4l/w^2`.
Dividing by `2/w^2` gives the Hermite equation `h'' - 2 s h' + 2 l h = 0`, so `h = H_l`. The
total Gouy phase is `(l + 1/2) psi + (m + 1/2) psi = (l + m + 1) psi`. The norm is
`integral H_l^2 exp(-s^2) ds = 2^l l! sqrt(pi)`; it gives the functions `F_l` of the code (the factor
`(2/pi)^(1/4) / sqrt(2^l l!)` times `H_l e^(-s^2/2)`) and, with `dx = w ds / sqrt(2)`, the factor
`1 / w` multiplying the code's two `F` functions. In detail, `integral F_l^2 ds = sqrt(2)`,
so each axis has `integral F_l(sqrt(2) x/w)^2 dx = w`, and the two-axis factor `1/w` normalises
power to 1. Equivalently, Hermite functions normalised to unit integral in `s` need `sqrt(2)/w`.
The polynomial norm follows from Rodrigues' identity
`H_l exp(-s^2) = (-1)^l (d/ds)^l exp(-s^2)`: integrate by parts `l` times; boundary terms vanish,
`(d/ds)^l H_l = 2^l l!`, and the remaining Gaussian integral is `sqrt(pi)`. The
recurrence in the steps is the three-term rule of the Hermite polynomials for `F_l`. Test:
`tests/citation_values.rs` (`hermite_gauss_solves_the_paraxial_equation`,
`hermite_and_laguerre_intensity_integrate_to_one`).

## hermite_gauss_intensity

Calculates `mag^2` of `hermite_gauss_amplitude`, without the phase. The result must be finite in `T`.

**Derivation.** The intensity is `|u|^2 = mag^2` of `hermite_gauss_amplitude`, because the factor
`exp(i phase)` has modulus 1; see the derivation there. The integral over the plane is 1 by the norm of
the functions `F_l`.

## laguerre_gauss_amplitude

Calculates the amplitude pair of `u = mag e^(i phase)` with `a = |l|`, `t = 2 (r / w)^2`,
`mag = sqrt(2 / pi) / w G_p^a(t)` and `phase = -k r^2 / (2 R) - l phi + (2 p + a + 1) psi`.

Steps: `G` is the normalised Laguerre function with the factor `t^(a/2) e^(-t/2)` inside. Start value
`G_0 = e^(-t/2)` for `a = 0`; for `a > 0` it is `exp(-t/2 + sum over k = 1..a of (1/2) ln(t / k))` when `t > 0`
and 0 when `t = 0`. Then `G_1 = (1 + a - t) G_0 / sqrt(1 + a)` and
`G_{n+1} = ((2n + 1 + a - t) G_n - sqrt(n (n + a)) G_{n-1}) / sqrt((n + 1)(n + 1 + a))`. `r < 0` gives `InvalidInput`.

**Derivation.** Start from the equation of `beam_radius` in polar coordinates. Put
`u = (1 / w) t^(a / 2) L(t) exp(-i k r^2 / (2 q)) exp(-i l phi) exp(i N psi)` with `t = 2 r^2 / w^2`,
`a = |l|`, `N = 2 p + a + 1` and `psi' = 2 / (k w^2)`. The equation becomes
`t L'' + (a + 1 - t) L' + ((N - a - 1)/2) L = 0`: use `t_r = 4r/w^2`,
`t_z = -2 (w'/w) t`, and `u_phiphi = -l^2 u`. The `l^2/r^2` term cancels the singular term from
`t^(a/2)` since `a^2 = l^2`; the quadratic phase terms cancel by `q' = 1`.
Choosing `N = 2p + a + 1` gives the associated Laguerre equation, so `L = L_p^a`. The norm is
`integral t^a exp(-t) (L_p^a)^2 dt = (p + a)! / p!` and `r dr = w^2 dt / 4`, so the squared constant
over the plane (`2 pi` from `phi`) is `2 p! / (pi (p + a)!)`: the factor `sqrt(2 / pi) / w` times the
normalised Laguerre function `G_p^a` (with `t^(a/2) e^(-t/2)` inside), computed by the recurrence of the
steps. To verify the polynomial norm, use
`t^a exp(-t) L_p^a(t) = (1/p!) (d/dt)^p (exp(-t) t^(p+a))`.
After `p` integrations by parts, the leading coefficient `(-1)^p/p!` gives
`(d/dt)^p L_p^a = (-1)^p`; hence the norm is
`(1/p!) integral exp(-t) t^(p+a) dt = (p+a)!/p!`. Boundary terms vanish at both ends for integer
`a >= 0`. The phase is `-k r^2 / (2 R) - l phi + (2 p + a + 1) psi`. Test: `tests/citation_values.rs`
(`laguerre_gauss_solves_the_paraxial_equation`, `hermite_and_laguerre_intensity_integrate_to_one`).

## laguerre_gauss_intensity

Calculates `mag^2` of `laguerre_gauss_amplitude`, without the phase.

**Derivation.** The intensity is `|u|^2 = mag^2` of `laguerre_gauss_amplitude` (the phase factor has
modulus 1); see the derivation there. The integral over the plane is 1 by the norm
`(p + a)! / p!` of the Laguerre functions.

## elliptical_gauss_amplitude

Calculates the amplitude of a beam with two waists `w0x`, `w0y` at two positions `z0x`, `z0y`: with `bx`, `by` the
beam data of the two axes at `z - z0x`, `z - z0y`,
`mag = sqrt(2 / pi) / sqrt(w_x w_y) exp(-(x / w_x)^2 - (y / w_y)^2)` and
`phase = -k_x x^2 / (2 R_x) - k_y y^2 / (2 R_y) + (psi_x + psi_y) / 2`.

**Derivation.** The equation of `beam_radius` separates into the factors `X(x, z)` and `Y(y, z)` (see
`hermite_gauss_amplitude`). Each factor is a one-dimensional solution with its own waist and waist
position: `X = (2/pi)^(1/4) w_x^(-1/2) exp(-(x / w_x)^2) exp(-i k x^2 / (2 R_x)) exp(i psi_x / 2)`, with
`w_x`, `R_x`, `psi_x` of `beam_radius` at `z - z0_x`; the factor `w^(-1/2)` and the half Gouy phase come
from `A^(1/2)` in one dimension, and the amplitude of an `l = 0` factor is `(2/pi)^(1/4) w^(-1/2)`. The
product has the amplitude `sqrt(2 / pi) / sqrt(w_x w_y) exp(-(x / w_x)^2 - (y / w_y)^2)` and the phase
of the method steps. Test: `elliptical_gauss_solves_the_paraxial_equation_and_is_normalised` in
`tests/citation_values.rs`.

