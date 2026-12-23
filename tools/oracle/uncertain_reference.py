"""Reference partial derivatives of every `_u` function of the library, at 50 digits.

Run from the repository root:  python3 -I tools/oracle/uncertain_reference.py
Writes tests/data/uncertain_reference.tsv. The formulas are the closed forms of the plain
functions (the module comments and the files of spec/); the derivatives are taken by mpmath
at 50 digits (mp.diff), never read from the Rust derivatives.

Columns: function, output, inputs (';' separated), gradient (';' separated, one partial per
input, in the order of the plain function).
"""

import pathlib
from collections.abc import Callable

import mpmath as mp

mp.mp.dps = 50
ROOT = pathlib.Path(__file__).resolve().parents[2]
PI = mp.pi
Num = mp.mpf
Out = list[Num]


def rayleigh_range(w: Num, lam: Num, n: Num) -> Out:
    """Give the formula `rayleigh_range` of the plain function (see the module note)."""
    return PI * n * w * w / lam


def beam_radius(w: Num, zr: Num, z: Num) -> Out:
    """Give the formula `beam_radius` of the plain function (see the module note)."""
    return w * mp.sqrt(1 + (z / zr) ** 2)


def wavefront_curvature(zr: Num, z: Num) -> Out:
    """Give the formula `wavefront_curvature` of the plain function (see the module note)."""
    return z / (z * z + zr * zr)


def gouy_phase(zr: Num, z: Num) -> Out:
    """Give the formula `gouy_phase` of the plain function (see the module note)."""
    return mp.atan2(z, zr)


def system_image(a: Num, b: Num, c: Num, d: Num, s: Num) -> Out:
    """Give the formula `system_image` of the plain function (see the module note)."""
    den = c * s + d
    return [-(a * s + b) / den, (a * d - b * c) / den]


def matrix_from_cardinal(power: Num, fpp: Num, bpp: Num, n_in: Num, n_out: Num) -> Out:
    """Give the formula `matrix_from_cardinal` of the plain function (see the module note)."""
    r = n_in / n_out
    c = -power / n_out
    a = 1 - c * bpp
    d = r + c * fpp
    return [a, (a * d - r) / c, c, d]


def cardinal_points(*x: Num) -> Out:
    """Give the formula `cardinal_points` of the plain function (see the module note)."""
    a, _b, c, d, n_in, n_out = x
    r = n_in / n_out
    return [
        -(n_out * c),
        d / c,
        -(a / c),
        (d - r) / c,
        (1 - a) / c,
        (d - 1) / c,
        (r - a) / c,
    ]


def compose(sa: Num, sb: Num, sc: Num, sd: Num, fa: Num, fb: Num, fc: Num, fd: Num) -> Out:
    """Give the product `second * first` of two ray matrices."""
    return [sa * fa + sb * fc, sa * fb + sb * fd, sc * fa + sd * fc, sc * fb + sd * fd]


def determinant(a: Num, b: Num, c: Num, d: Num) -> Out:
    """Give the determinant `a d - b c` of a ray matrix."""
    return a * d - b * c


def trace_ray(a: Num, b: Num, c: Num, d: Num, y: Num, u: Num) -> Out:
    """Give the height and the slope of the ray after the matrix."""
    return [a * y + b * u, c * y + d * u]


def matrix_power_3(a: Num, b: Num, c: Num, d: Num) -> Out:
    """Give the third power of a ray matrix (the integer n is exact and fixed at 3)."""
    m = mp.matrix([[a, b], [c, d]])
    p = m * m * m
    return [p[0, 0], p[0, 1], p[1, 0], p[1, 1]]


def transform_q(a: Num, b: Num, c: Num, d: Num, qr: Num, qi: Num) -> Out:
    """Give the real and imaginary part of `(A q + B) / (C q + D)`."""
    q = mp.mpc(qr, qi)
    r = (a * q + b) / (c * q + d)
    return [r.real, r.imag]


def mode_overlap(r1: Num, i1: Num, r2: Num, i2: Num) -> Out:
    """Give the power overlap of two beams from their complex beam parameters."""
    return 4 * i1 * i2 / ((r1 - r2) ** 2 + (i1 + i2) ** 2)


def round_trip_q(a: Num, b: Num, c: Num, d: Num) -> Out:
    """Give the real and imaginary part of the eigenmode `q` of a round-trip matrix."""
    t = (a + d) / 2
    s = mp.sqrt(1 - t * t)
    h = (d - a) / 2
    den = h * h + s * s
    return [b * h / den, abs(b) * s / den]


def round_trip_gouy(a: Num, b: Num, c: Num, d: Num) -> Out:
    """Give the round-trip Gouy phase."""
    t = (a + d) / 2
    phase = mp.atan2(mp.sqrt(1 - t * t), t)
    return phase if b > 0 else 2 * PI - phase


def round_trip_stability(a: Num, b: Num, c: Num, d: Num) -> Out:
    """Give the stability parameter `(a + d) / 2`."""
    return (a + d) / 2


def g_parameter(length: Num, curvature: Num) -> Out:
    """Give the formula `g_parameter` of the plain function (see the module note)."""
    return 1 - length * curvature


def _cavity_terms(length: Num, c1: Num, c2: Num) -> Out:
    """Give the formula `_cavity_terms` of the plain function (see the module note)."""
    g1 = 1 - length * c1
    g2 = 1 - length * c2
    p = g1 * g2
    q = 1 - p
    den = g1 + g2 - 2 * p
    return g1, g2, p, q, den


def cavity_waist(length: Num, c1: Num, c2: Num, lam: Num) -> Out:
    """Give the formula `cavity_waist` of the plain function (see the module note)."""
    g1, g2, p, q, den = _cavity_terms(length, c1, c2)
    radius = mp.sqrt(lam * length / PI * mp.sqrt(p * q) / abs(den))
    position = length * g2 * (1 - g1) / den
    return [radius, position]


def mirror_spot_radii(length: Num, c1: Num, c2: Num, lam: Num) -> Out:
    """Give the formula `mirror_spot_radii` of the plain function (see the module note)."""
    g1, g2, _p, q, _den = _cavity_terms(length, c1, c2)
    k = lam * length / PI
    return [mp.sqrt(k * mp.sqrt(g2 / (g1 * q))), mp.sqrt(k * mp.sqrt(g1 / (g2 * q)))]


def gouy_phase_one_pass(length: Num, c1: Num, c2: Num) -> Out:
    """Give the formula `gouy_phase_one_pass` of the plain function (see the module note)."""
    g1, _g2, p, q, _den = _cavity_terms(length, c1, c2)
    root = mp.sqrt(p)
    return mp.atan2(mp.sqrt(q), -root if g1 < 0 else root)


def waist_after_system(*x: Num) -> Out:
    """Give the formula `waist_after_system` of the plain function."""
    a, b, c, d, w0, pos, lam, n_in, n_out = x
    zr1 = PI * n_in * w0 * w0 / lam
    q1 = mp.mpc(-pos, zr1)
    q2 = (a * q1 + b) / (c * q1 + d)
    return [mp.sqrt(lam * q2.imag / (PI * n_out)), -q2.real]


def mode_matching_distances(w_in: Num, w_out: Num, f: Num, lam: Num, n: Num) -> Out:
    """Give the formula `mode_matching_distances` of the plain function (see the module note)."""
    f0 = PI * n * w_in * w_out / lam
    x = mp.sqrt(f - f0) * mp.sqrt(f) * mp.sqrt(1 + f0 / f)
    return [f + (w_in / w_out) * x, f + (w_out / w_in) * x]


# (function, output names, formula, points)
CASES = [
    (
        "rayleigh_range",
        ["value"],
        lambda *x: [rayleigh_range(*x)],
        [(1e-3, 1e-6, 1.0), (2.5e-4, 6.33e-7, 1.5)],
    ),
    ("beam_radius", ["value"], lambda *x: [beam_radius(*x)], [(1e-3, 0.5, 0.3), (2e-4, 0.1, -0.4)]),
    (
        "wavefront_curvature",
        ["value"],
        lambda *x: [wavefront_curvature(*x)],
        [(0.5, 0.3), (0.1, -0.4)],
    ),
    ("gouy_phase", ["value"], lambda *x: [gouy_phase(*x)], [(0.5, 0.3), (0.1, -0.4)]),
    (
        "system_image",
        ["distance", "magnification"],
        system_image,
        [(1.0, 0.2, -2.0, 1.1, 1.5), (0.9, 0.4, -0.7, 1.3, 2.0)],
    ),
    (
        "matrix_from_cardinal",
        ["a", "b", "c", "d"],
        matrix_from_cardinal,
        [(2.0, 0.1, 0.2, 1.0, 1.5), (-1.5, 0.3, -0.2, 1.2, 1.0)],
    ),
    (
        "cardinal_points",
        [
            "power",
            "front_focal_point",
            "back_focal_point",
            "front_principal_point",
            "back_principal_point",
            "front_nodal_point",
            "back_nodal_point",
        ],
        cardinal_points,
        [(0.9, 0.4, -0.7, 1.3, 1.0, 1.5), (1.0, 0.2, -2.0, 1.1, 1.2, 1.0)],
    ),
    ("g_parameter", ["value"], lambda *x: [g_parameter(*x)], [(0.5, 1.0), (1.0, 0.3)]),
    (
        "compose",
        ["a", "b", "c", "d"],
        compose,
        [(1.0, 0.5, -0.2, 1.1, 0.9, 0.3, -0.4, 1.2), (1.5, -0.5, 0.3, 0.8, 1.0, 0.2, 0.1, 0.7)],
    ),
    (
        "determinant",
        ["value"],
        lambda *x: [determinant(*x)],
        [(1.0, 0.5, -0.2, 1.1), (1.5, -0.5, 0.3, 0.8)],
    ),
    (
        "trace_ray",
        ["height", "slope"],
        trace_ray,
        [(1.0, 0.5, -0.2, 1.1, 0.003, -0.01), (1.5, -0.5, 0.3, 0.8, -0.002, 0.02)],
    ),
    (
        "matrix_power",
        ["a", "b", "c", "d"],
        matrix_power_3,
        [(1.0, 0.5, -0.2, 1.1), (0.7, -0.5, 0.3, 0.8)],
    ),
    (
        "transform_q",
        ["re", "im"],
        transform_q,
        [(1.0, 0.5, -0.2, 1.1, 0.3, 0.8), (0.9, 0.4, -0.7, 1.3, -0.2, 1.5)],
    ),
    (
        "mode_overlap",
        ["value"],
        lambda *x: [mode_overlap(*x)],
        [(0.1, 0.8, 0.4, 1.1), (-0.2, 1.5, 0.3, 0.9)],
    ),
    ("round_trip_q", ["re", "im"], round_trip_q, [(0.6, 1.2, -0.5, 0.4), (0.3, -0.8, 0.7, 0.5)]),
    (
        "round_trip_gouy",
        ["value"],
        lambda *x: [round_trip_gouy(*x)],
        [(0.6, 1.2, -0.5, 0.4), (0.3, -0.8, 0.7, 0.5)],
    ),
    (
        "round_trip_stability",
        ["value"],
        lambda *x: [round_trip_stability(*x)],
        [(0.6, 1.2, -0.5, 0.4), (0.3, -0.8, 0.7, 0.5)],
    ),
    (
        "cavity_waist",
        ["radius", "position"],
        cavity_waist,
        [(1.0, 0.3, 0.6, 1e-6), (0.5, 1.2, 0.9, 6.33e-7)],
    ),
    (
        "mirror_spot_radii",
        ["spot_1", "spot_2"],
        mirror_spot_radii,
        [(1.0, 0.3, 0.6, 1e-6), (0.5, 1.2, 0.9, 6.33e-7)],
    ),
    (
        "gouy_phase_one_pass",
        ["value"],
        lambda *x: [gouy_phase_one_pass(*x)],
        [(1.0, 0.3, 0.6), (0.5, 1.2, 0.9)],
    ),
    (
        "waist_after_system",
        ["radius", "position"],
        waist_after_system,
        [
            (0.9, 0.4, -0.7, 1.3, 1e-3, -0.2, 1e-6, 1.0, 1.5),
            (1.0, 0.5, 0.0, 1.0, 2e-4, 0.1, 6.33e-7, 1.0, 1.0),
        ],
    ),
    (
        "mode_matching_distances",
        ["distance_in", "distance_out"],
        mode_matching_distances,
        [(1e-3, 2e-3, 10.0, 1e-6, 1.0), (5e-4, 1e-3, 6.0, 6.33e-7, 1.5)],
    ),
]


def main() -> None:
    """Write tests/data/uncertain_reference.tsv."""
    lines = []
    for name, outputs, formula, points in CASES:
        for point in points:
            x = tuple(mp.mpf(repr(v)) for v in point)
            for index, output in enumerate(outputs):

                def f(*args: Num, index: int = index, formula: Callable[..., Out] = formula) -> Num:
                    return mp.re(formula(*args)[index])

                grad = []
                for i in range(len(x)):
                    order = tuple(1 if j == i else 0 for j in range(len(x)))
                    grad.append(mp.diff(f, x, order))
                lines.append(
                    "\t".join(
                        [
                            name,
                            output,
                            ";".join(repr(v) for v in point),
                            ";".join(mp.nstr(g, 45) for g in grad),
                        ]
                    )
                )
    out = ROOT / "tests" / "data" / "uncertain_reference.tsv"
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
