# Methods: modes

Symbols: `w0` waist radius, `lambda0` vacuum wavelength, `n` index, `z` distance from the waist,
`zR = pi n w0^2 / lambda0`, `w = w0 hypot(1, z / zR)`, curvature `1 / R = (z / h) / h` with
`h = hypot(z, zR)`, Gouy phase `psi = atan2(z, zR)`, wave number `k = 2 pi n / lambda0`. The sign rule of
the phase is the one of spec/modes.yaml. The orders `l`, `m`, `p` are at most `MAX_ORDER = 10000`; `r >= 0`;
all other numbers are finite. The work is done in `f64` with `libm` and the result is converted to `T`;
a result that is not finite in `T` gives `NoValue`.

The equations of the Hermite-Gauss and Laguerre-Gauss modes come from a web article that the task text
gave (the spec says `read: via`). A web page is not an accepted source of the owner decision of
2026-12-25 (licence CC BY-SA), so these functions stay in the gap list until a paper is read.

## hermite_gauss_amplitude

Calculates the complex amplitude as a pair (re, im) of `u = mag e^(i phase)` with
`mag = F_l(sqrt2 x / w) F_m(sqrt2 y / w) / w` and
`phase = -k (x^2 + y^2) / (2 R) + (l + m + 1) psi`.

Steps: `F_j(s)` is the normalised function `H_j(s) e^(-s^2/2)` with the factor `(2/pi)^(1/4) / sqrt(2^j j!)`
built by the recurrence `F_0 = (2/pi)^(1/4) e^(-s^2/2)`, `F_1 = sqrt2 s F_0`,
`F_{j+1} = sqrt(2 / (j + 1)) s F_j - sqrt(j / (j + 1)) F_{j-1}`. The Rayleigh range must be finite and `> 0`.

## hermite_gauss_intensity

Calculates `mag^2` of `hermite_gauss_amplitude`, without the phase. The result must be finite in `T`.

## laguerre_gauss_amplitude

Calculates the amplitude pair of `u = mag e^(i phase)` with `a = |l|`, `t = 2 (r / w)^2`,
`mag = sqrt(2 / pi) / w G_p^a(t)` and `phase = -k r^2 / (2 R) - l phi + (2 p + a + 1) psi`.

Steps: `G` is the normalised Laguerre function with the factor `t^(a/2) e^(-t/2)` inside. Start value
`G_0 = e^(-t/2)` for `a = 0`; for `a > 0` it is `exp(-t/2 + sum over k = 1..a of (1/2) ln(t / k))` when `t > 0`
and 0 when `t = 0`. Then `G_1 = (1 + a - t) G_0 / sqrt(1 + a)` and
`G_{n+1} = ((2n + 1 + a - t) G_n - sqrt(n (n + a)) G_{n-1}) / sqrt((n + 1)(n + 1 + a))`. `r < 0` gives `InvalidInput`.

## laguerre_gauss_intensity

Calculates `mag^2` of `laguerre_gauss_amplitude`, without the phase.

## elliptical_gauss_amplitude

Calculates the amplitude of a beam with two waists `w0x`, `w0y` at two positions `z0x`, `z0y`: with `bx`, `by` the
beam data of the two axes at `z - z0x`, `z - z0y`,
`mag = sqrt(2 / pi) / sqrt(w_x w_y) exp(-(x / w_x)^2 - (y / w_y)^2)` and
`phase = -k_x x^2 / (2 R_x) - k_y y^2 / (2 R_y) + (psi_x + psi_y) / 2`.
