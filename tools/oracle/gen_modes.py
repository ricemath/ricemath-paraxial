"""Generate mode-amplitude data: python -I tools/oracle/gen_modes.py --date YYYY-MM-DD.

Route O: the equations of the task text (Wikipedia "Gaussian beam", Hermite-Gaussian and
Laguerre-Gaussian modes) with mpmath Hermite and Laguerre polynomials at 150 digits. Route S: in
the same run, mpmath checks that the field satisfies d2u/dx2 + d2u/dy2 - 2 i k du/dz = 0 and
that a Laguerre-Gauss mode integrates to 1 (stops on a failure). No code of the crate is used.
"""

import argparse
import pathlib
import platform
from collections.abc import Iterator
from importlib import import_module

# Oracle-only dependency, provided by the isolated generator environment.
mp = import_module("mpmath")

ROOT = pathlib.Path(__file__).resolve().parents[2]
W0, LAM = mp.mpf("1e-3"), mp.mpf("1e-6")
QUARTER = mp.mpf("0.25")
ELLIPTICAL = "elliptical_gauss_amplitude"
HG_ORDERS = [(0, 0), (1, 0), (0, 3), (2, 2), (5, 7), (20, 15), (100, 0), (40, 60)]
LG_ORDERS = [(0, 0), (0, 3), (2, -1), (3, 2), (10, -5), (40, 20), (100, 0), (0, 100)]
HG_POINTS = [(0, 0, 0), (0.3, -0.7, 0.3), (-1.1, 0.5, -2), (2.5, 1.5, 5)]
LG_POINTS = [(0, 0.2, 0), (0.4, 1.0, 0.3), (1.3, -2.0, -2), (2.0, 3.0, 5)]
ELLIPTICAL_CASES = [
    (1e-3, 1e-3, 0, 0, 0, 0, 0),
    (1e-3, 2e-3, 0, 0, 1e-3, 1e-3, 1),
    (5e-4, 1e-3, 0.5, -0.5, 2e-4, -6e-4, 2),
    (1e-3, 3e-4, -1, 2, -1e-3, 3e-4, 0.4),
]


def beam(waist: float, index: float, z: float) -> tuple:
    """Return the radius, 1/R, the Rayleigh range and k at z."""
    zr = mp.pi * index * waist**2 / LAM
    return waist * mp.sqrt(1 + (z / zr) ** 2), z / (z**2 + zr**2), zr, 2 * mp.pi * index / LAM


def hg(orders: tuple, pos: tuple, index: float) -> complex:
    """Hermite-Gauss field at pos = (x, y, z)."""
    order_x, order_y = orders
    x, y, z = pos
    w, curv, zr, k = beam(W0, index, z)

    def norm(j: int) -> complex:
        return (2 / mp.pi) ** QUARTER / mp.sqrt(2**j * mp.factorial(j))

    mag = (
        norm(order_x)
        * norm(order_y)
        / w
        * mp.hermite(order_x, mp.sqrt(2) * x / w)
        * mp.hermite(order_y, mp.sqrt(2) * y / w)
        * mp.exp(-(x**2 + y**2) / w**2)
    )
    phase = -k * (x**2 + y**2) * curv / 2 + (order_x + order_y + 1) * mp.atan(z / zr)
    return mag * mp.exp(1j * phase)


def lg(orders: tuple, pos: tuple, index: float) -> complex:
    """Laguerre-Gauss field at pos = (r, phi, z)."""
    p, twist = orders
    r, phi, z = pos
    w, curv, zr, k = beam(W0, index, z)
    a = abs(twist)
    c = mp.sqrt(2 * mp.factorial(p) / (mp.pi * mp.factorial(p + a)))
    mag = (
        c
        / w
        * (r * mp.sqrt(2) / w) ** a
        * mp.exp(-(r**2) / w**2)
        * mp.laguerre(p, a, 2 * r**2 / w**2)
    )
    phase = -k * r**2 * curv / 2 - twist * phi + (2 * p + a + 1) * mp.atan(z / zr)
    return mag * mp.exp(1j * phase)


def ell(pos: tuple, waists: tuple, foci: tuple, index: float) -> complex:
    """Elliptical field: pos = (x, y, z), waists = (wx, wy), foci = (z0x, z0y)."""
    x, y, z = pos
    out = mp.mpf(1)
    for q, w0, z0 in ((x, waists[0], foci[0]), (y, waists[1], foci[1])):
        w, curv, zr, k = beam(w0, index, z - z0)
        out *= (
            (2 / (mp.pi * w**2)) ** QUARTER
            * mp.exp(-(q**2) / w**2)
            * mp.exp(1j * (-k * q**2 * curv / 2 + mp.atan((z - z0) / zr) / 2))
        )
    return out


def rows() -> Iterator[tuple]:
    """Yield (function, args, value, scale); scale is (1 + |phase| + orders) / w, a bound."""
    for order_x, order_y in HG_ORDERS:
        edge = (3.0 + (order_x + order_y) ** 0.5, -2.0, 0.1)
        for n in (mp.mpf(1), mp.mpf("1.5")):
            zr = mp.pi * n * W0**2 / LAM
            for cx, cy, zf in (*HG_POINTS, edge):
                pos = (mp.mpf(cx) * W0, mp.mpf(cy) * W0, mp.mpf(zf) * zr)
                w, curv, _, k = beam(W0, n, pos[2])
                ph = abs(k * (pos[0] ** 2 + pos[1] ** 2) * curv / 2) + (order_x + order_y + 1) * 1.6
                yield (
                    "hermite_gauss_amplitude",
                    [order_x, order_y, *pos, W0, LAM, n],
                    hg((order_x, order_y), pos, n),
                    (1 + ph + order_x + order_y) / w,
                )
    for p, twist in LG_ORDERS:
        edge = (1.0 + (2 * p + abs(twist)) ** 0.5 * 1.1, 0.5, 0.1)
        for n in (mp.mpf(1), mp.mpf("1.5")):
            zr = mp.pi * n * W0**2 / LAM
            for cr, phi, zf in (*LG_POINTS, edge):
                pos = (mp.mpf(cr) * W0, mp.mpf(phi), mp.mpf(zf) * zr)
                w, curv, _, k = beam(W0, n, pos[2])
                ph = (
                    abs(k * pos[0] ** 2 * curv / 2)
                    + abs(twist) * 3
                    + (2 * p + abs(twist) + 1) * 1.6
                )
                yield (
                    "laguerre_gauss_amplitude",
                    [p, twist, *pos, W0, LAM, n],
                    lg((p, twist), pos, n),
                    (1 + ph + 2 * p + abs(twist)) / w,
                )
    for wx, wy, z0x, z0y, x, y, z in ELLIPTICAL_CASES:
        a = [mp.mpf(v) for v in (x, y, z, wx, wy, z0x, z0y)]
        w = max(beam(a[3], 1, a[2] - a[5])[0], beam(a[4], 1, a[2] - a[6])[0])
        yield (
            ELLIPTICAL,
            [*a, LAM, mp.mpf(1)],
            ell(tuple(a[:3]), (a[3], a[4]), (a[5], a[6]), mp.mpf(1)),
            8000 / w,
        )


def check_routes() -> None:
    """Route S: paraxial wave equation and normalisation in mpmath; raise on a failure."""
    n = mp.mpf(1)
    k = 2 * mp.pi * n / LAM

    def hermite_field(x: float, y: float, z: float) -> complex:
        return hg((2, 1), (x, y, z), n)

    def laguerre_field(x: float, y: float, z: float) -> complex:
        return lg((1, 2), (mp.sqrt(x**2 + y**2), mp.atan2(y, x), z), n)

    for f in (hermite_field, laguerre_field):
        point = (mp.mpf("0.0004"), mp.mpf("-0.0003"), mp.mpf("1.3"))
        xx = mp.diff(f, point, (2, 0, 0))
        res = xx + mp.diff(f, point, (0, 2, 0)) - 2j * k * mp.diff(f, point, (0, 0, 1))
        if abs(res) >= mp.mpf("1e-20") * abs(xx):
            msg = f"paraxial equation fails: {res}"
            raise ValueError(msg)
    tot = mp.quad(
        lambda r: abs(lg((1, 2), (r, 0, mp.mpf("0.7")), n)) ** 2 * 2 * mp.pi * r,
        [0, W0, 4 * W0, 10 * W0],
    )
    if abs(tot - 1) >= mp.mpf("1e-20"):
        msg = f"normalisation fails: {tot}"
        raise ValueError(msg)


def fmt_args(name: str, a: list) -> str:
    """Write the arguments: two whole orders first, except for the elliptical beam."""
    whole = 0 if name == ELLIPTICAL else 2
    return ";".join(str(int(t)) if i < whole else repr(float(t)) for i, t in enumerate(a))


def generate(date: str) -> None:
    """Write tests/data/modes.tsv."""
    with mp.workdps(150):
        check_routes()
        out = []
        for name, a, v, scale in rows():
            if name != ELLIPTICAL:
                iv = abs(v) ** 2
                cols = [name.replace("amplitude", "intensity"), fmt_args(name, a)]
                cols += [repr(float(iv)), "0.0", mp.nstr(iv, 40), "0", repr(float(scale**2))]
                out.append("\t".join(cols))
            cols = [name, fmt_args(name, a), repr(float(v.real)), repr(float(v.imag))]
            cols += [mp.nstr(v.real, 40), mp.nstr(v.imag, 40), repr(float(scale))]
            out.append("\t".join(cols))
    header = (
        f"# gen_modes.py 1.0; Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"{date}; O 150 digits; S paraxial equation and normalisation checked in the run\n"
        "# check: |y - o| <= 256 eps scale per part; scale = (1 + |phase| + orders) / w\n"
        "# function\targs\tre\tim\tre_dec\tim_dec\tscale\n"
    )
    path = ROOT / "tests/data/modes.tsv"
    path.write_text(header + "\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
