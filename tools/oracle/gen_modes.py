"""Generate mode-amplitude data: python -I tools/oracle/gen_modes.py --date YYYY-MM-DD.

Route O: the equations of the task text (Wikipedia "Gaussian beam", Hermite-Gaussian and
Laguerre-Gaussian modes) with mpmath Hermite and Laguerre polynomials at 150 digits. Route S: in
the same run, mpmath checks that the field satisfies d2u/dx2 + d2u/dy2 - 2 i k du/dz = 0 and
that low orders integrate to 1 (stops on a failure). No code of the crate is used.
"""

import argparse
import pathlib
import platform

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
W0, LAM = mp.mpf("1e-3"), mp.mpf("1e-6")


def beam(w0, lam, n, z):
    zr = mp.pi * n * w0**2 / lam
    return w0 * mp.sqrt(1 + (z / zr) ** 2), z / (z**2 + zr**2), zr, 2 * mp.pi * n / lam


def hg(l, m, x, y, z, w0, lam, n):
    w, curv, zr, k = beam(w0, lam, n, z)
    nj = lambda j: (2 / mp.pi) ** mp.mpf("0.25") / mp.sqrt(2**j * mp.factorial(j))
    mag = (
        nj(l)
        * nj(m)
        / w
        * mp.hermite(l, mp.sqrt(2) * x / w)
        * mp.hermite(m, mp.sqrt(2) * y / w)
        * mp.exp(-(x**2 + y**2) / w**2)
    )
    return (
        mag
        * mp.expjpi(0)
        * mp.exp(1j * (-k * (x**2 + y**2) * curv / 2 + (l + m + 1) * mp.atan(z / zr)))
    )


def lg(p, l, r, phi, z, w0, lam, n):
    w, curv, zr, k = beam(w0, lam, n, z)
    a = abs(l)
    c = mp.sqrt(2 * mp.factorial(p) / (mp.pi * mp.factorial(p + a)))
    mag = (
        c
        / w
        * (r * mp.sqrt(2) / w) ** a
        * mp.exp(-(r**2) / w**2)
        * mp.laguerre(p, a, 2 * r**2 / w**2)
    )
    return mag * mp.exp(1j * (-k * r**2 * curv / 2 - l * phi + (2 * p + a + 1) * mp.atan(z / zr)))


def ell(x, y, z, wx, wy, z0x, z0y, lam, n):
    out = mp.mpf(1)
    for q, w0, z0 in ((x, wx, z0x), (y, wy, z0y)):
        w, curv, zr, k = beam(w0, lam, n, z - z0)
        out *= (
            (2 / (mp.pi * w**2)) ** mp.mpf("0.25")
            * mp.exp(-(q**2) / w**2)
            * mp.exp(1j * (-k * q**2 * curv / 2 + mp.atan((z - z0) / zr) / 2))
        )
    return out


def rows():
    """Yield (function, args, value, scale); scale is (1 + |phase| + orders) / w, a bound."""
    for l, m in [(0, 0), (1, 0), (0, 3), (2, 2), (5, 7), (20, 15), (100, 0), (40, 60)]:
        for n in (1, mp.mpf("1.5")):
            for cx, cy, zf in [
                (0, 0, 0),
                (0.3, -0.7, 0.3),
                (-1.1, 0.5, -2),
                (2.5, 1.5, 5),
                (3.0 + (l + m) ** 0.5, -2.0, 0.1),
            ]:
                zr = mp.pi * n * W0**2 / LAM
                x, y, z = mp.mpf(cx) * W0, mp.mpf(cy) * W0, mp.mpf(zf) * zr
                w, curv, _, k = beam(W0, LAM, n, z)
                ph = abs(k * (x**2 + y**2) * curv / 2) + (l + m + 1) * 1.6
                yield (
                    "hermite_gauss_amplitude",
                    [l, m, x, y, z, W0, LAM, n],
                    hg(l, m, x, y, z, W0, LAM, n),
                    (1 + ph + l + m) / w,
                )
    for p, l in [(0, 0), (0, 3), (2, -1), (3, 2), (10, -5), (40, 20), (100, 0), (0, 100)]:
        for n in (1, mp.mpf("1.5")):
            for cr, phi, zf in [
                (0, 0.2, 0),
                (0.4, 1.0, 0.3),
                (1.3, -2.0, -2),
                (2.0, 3.0, 5),
                (1.0 + (2 * p + abs(l)) ** 0.5 * 1.1, 0.5, 0.1),
            ]:
                zr = mp.pi * n * W0**2 / LAM
                r, z = mp.mpf(cr) * W0, mp.mpf(zf) * zr
                w, curv, _, k = beam(W0, LAM, n, z)
                ph = abs(k * r**2 * curv / 2) + abs(l) * 3 + (2 * p + abs(l) + 1) * 1.6
                yield (
                    "laguerre_gauss_amplitude",
                    [p, l, r, mp.mpf(phi), z, W0, LAM, n],
                    lg(p, l, r, mp.mpf(phi), z, W0, LAM, n),
                    (1 + ph + 2 * p + abs(l)) / w,
                )
    for wx, wy, z0x, z0y, x, y, z in [
        (1e-3, 1e-3, 0, 0, 0, 0, 0),
        (1e-3, 2e-3, 0, 0, 1e-3, 1e-3, 1),
        (5e-4, 1e-3, 0.5, -0.5, 2e-4, -6e-4, 2),
        (1e-3, 3e-4, -1, 2, -1e-3, 3e-4, 0.4),
    ]:
        a = [mp.mpf(v) for v in (x, y, z, wx, wy, z0x, z0y)] + [LAM, mp.mpf(1)]
        w = max(beam(a[3], LAM, 1, a[2] - a[5])[0], beam(a[4], LAM, 1, a[2] - a[6])[0])
        yield ("elliptical_gauss_amplitude", a, ell(*a), 1000 * 1.0 / w * 8)


def check_routes():
    """Route S: paraxial wave equation and normalisation in mpmath."""
    n = mp.mpf(1)
    k = 2 * mp.pi * n / LAM
    for f in (
        lambda x, y, z: hg(2, 1, x, y, z, W0, LAM, n),
        lambda x, y, z: lg(1, 2, mp.sqrt(x**2 + y**2), mp.atan2(y, x), z, W0, LAM, n),
    ):
        x, y, z = mp.mpf("0.0004"), mp.mpf("-0.0003"), mp.mpf("1.3")
        res = (
            mp.diff(f, (x, y, z), (2, 0, 0))
            + mp.diff(f, (x, y, z), (0, 2, 0))
            - 2j * k * mp.diff(f, (x, y, z), (0, 0, 1))
        )
        assert abs(res) < mp.mpf("1e-20") * abs(mp.diff(f, (x, y, z), (2, 0, 0))), res
    tot = mp.quad(
        lambda r: abs(lg(1, 2, r, 0, 0.7, W0, LAM, n)) ** 2 * 2 * mp.pi * r,
        [0, W0, 4 * W0, 10 * W0],
    )
    assert abs(tot - 1) < mp.mpf("1e-20"), tot


def generate(date):
    with mp.workdps(150):
        check_routes()
        out = []
        for name, a, v, scale in rows():
            if name != "elliptical_gauss_amplitude":
                iname = name.replace("amplitude", "intensity")
                iargs = ";".join(str(int(t)) if i < 2 else repr(float(t)) for i, t in enumerate(a))
                iv = abs(v) ** 2
                out.append(
                    "\t".join(
                        [
                            iname,
                            iargs,
                            repr(float(iv)),
                            "0.0",
                            mp.nstr(iv, 40),
                            "0",
                            repr(float(scale**2)),
                        ]
                    )
                )
            args = ";".join(
                str(int(t)) if i < 2 and name != "elliptical_gauss_amplitude" else repr(float(t))
                for i, t in enumerate(a)
            )
            out.append(
                "\t".join(
                    [
                        name,
                        args,
                        repr(float(v.real)),
                        repr(float(v.imag)),
                        mp.nstr(v.real, 40),
                        mp.nstr(v.imag, 40),
                        repr(float(scale)),
                    ]
                )
            )
    header = (
        f"# gen_modes.py 1.0; Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"{date}; O 150 digits; S paraxial equation and normalisation checked in the run\n"
        "# check: |y - o| <= 256 eps scale per part; scale = (1 + |phase| + orders) / w\n"
        "# function\targs\tre\tim\tre_dec\tim_dec\tscale\n"
    )
    (ROOT / "tests/data/modes.tsv").write_text(header + "\n".join(out) + "\n", encoding="utf-8")
    print(len(out), "rows")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
