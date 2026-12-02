"""Generate real-ray fixtures: python -I tools/oracle/gen_real_ray.py --date YYYY-MM-DD."""

import argparse
import math
import pathlib
import platform
import runpy
from types import SimpleNamespace

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
F = SimpleNamespace(**runpy.run_path(str(ROOT / "tools/oracle/formulas.py")))
mp = F.mp
NAMES = ("height", "slope")


def route_o(a: list) -> list | None:
    """Route O: vector geometry and the vector Snell law; None when no value."""
    c, n1, n2, y, t = a
    m = 1 / mp.sqrt(1 + t * t)
    lam = t * m
    b = m - c * y * lam
    disc = b * b - (c * y) ** 2
    if disc < 0 or b <= 0:
        return None
    s = (b - mp.sqrt(disc)) / c if c else mp.mpf(0)
    py, pz = y + s * lam, s * m
    n = (-c * py, 1 - c * pz)
    cos_i = lam * n[0] + m * n[1]
    mu = n1 / n2
    k = 1 - mu * mu * (1 - cos_i * cos_i)
    if cos_i <= 0 or k < 0:
        return None
    g = mp.sqrt(k) - mu * cos_i
    dy, dz = mu * lam + g * n[0], mu * m + g * n[1]
    if dz <= 0:
        return None
    return [py - pz * dy / dz, dy / dz]


def route_s(a: list) -> list | None:
    """Route S: angle form, sin I from the ray and the centre, U' = U - I + I'."""
    c, n1, n2, y, t = a
    u = mp.atan(t)
    sin_i = mp.sin(u) + c * y * mp.cos(u)
    sin_r = n1 / n2 * sin_i
    if abs(sin_i) >= 1 or abs(sin_r) >= 1:
        return None
    i, r = mp.asin(sin_i), mp.asin(sin_r)
    psi = u - i
    if c:
        py, pz = -mp.sin(psi) / c, (1 - mp.cos(psi)) / c
        if abs(psi) >= mp.pi / 2:
            return None
    else:
        py, pz = y, mp.mpf(0)
    u2 = u - i + r
    if abs(u2) >= mp.pi / 2:
        return None
    return [py - pz * mp.tan(u2), mp.tan(u2)]


def mirror(dtype: type, a: list) -> list:
    """Float mirror of the Rust method in dtype, used only to measure k."""
    c, n1, n2, y, t = (dtype(v) for v in a)
    one = dtype(1)
    m = one / np.sqrt(one + t * t)
    lam = t * m
    b = m - c * y * lam
    s = c * y * y / (b + np.sqrt(b * b - c * y * (c * y)))
    py, pz = y + s * lam, s * m
    ny, nz = dtype(0) - c * py, one - c * pz
    cos_i, sin_i = lam * ny + m * nz, lam * nz - m * ny
    mu = n1 / n2
    cos_r = np.sqrt(one - mu * mu * (sin_i * sin_i))
    g = ((n2 - n1) * (n2 + n1) / (n2 * n2)) / (cos_r + mu * cos_i)
    dy, dz = mu * lam + g * ny, mu * m + g * nz
    return [py - pz * (dy / dz), dy / dz]


def route_x(a: list) -> list:
    """Route X: numpy float64 angle form."""
    c, n1, n2, y, t = map(float, a)
    u = np.arctan(t)
    si = np.sin(u) + c * y * np.cos(u)
    i, r = np.arcsin(si), np.arcsin(n1 / n2 * si)
    psi = u - i
    py, pz = (-np.sin(psi) / c, (1 - np.cos(psi)) / c) if c else (y, 0.0)
    u2 = u - i + r
    return [py - pz * np.tan(u2), np.tan(u2)]


def cases() -> list:
    """Return (name, [c, n, n', y, tan U]) with error cases last."""
    rnd = np.random.default_rng(7)
    out = []
    pairs = [(1, 1.5), (1.5, 1), (1, 2), (2, 1), (1.33, 1)]
    curves = [1, -1, .25, -.25, .05, 0]
    for i in range(120):
        c = float(rnd.choice(curves))
        f = float(rnd.choice([0, .3, -.5, .6, .9, -.9, .1]))
        y = f / abs(c) if c else float(rnd.choice([.3, -.7, 2]))
        t = float(rnd.choice([-.5, 0, .2, .5, -.1, .05]))
        n1, n2 = pairs[int(rnd.integers(len(pairs)))]
        si = (t + c * y) / math.sqrt(1 + t * t)
        if any(.97 < abs(v) < 1.03 for v in (si, si * n1 / n2)):
            continue
        out.append((f"g{i}", [mp.mpf(c), mp.mpf(n1), mp.mpf(n2), mp.mpf(y), mp.mpf(t)]))
    for i, c in enumerate([1, -.5, .2]):
        y = mp.mpf(.4) / abs(c)
        out.extend([(f"centre{i}", [mp.mpf(c), mp.mpf(1), mp.mpf(1.5), y, -c * y]),
                    (f"centreR{i}", [mp.mpf(c), mp.mpf(2), mp.mpf(1.2), y, -c * y])])
    for i, (c, n1, n2, y, t) in enumerate([(1, 1, 1.5, 1.5, 0), (-1, 1, 1.5, 2, 0),
                                           (.5, 1, 1.5, 4, .1), (1, 1.5, 1, .8, 0),
                                           (0, 1.5, 1, 0, 1), (0, 2, 1, .2, .9),
                                           (.5, 1.5, 1, 1, .3), (-.5, 1.5, 1, -1.2, .1)]):
        out.append((f"error{i}", [mp.mpf(v) for v in (c, n1, n2, y, t)]))
    return out


def row_data(name: str, exact: list, dtype: type) -> list[str]:
    """Return the two rows (height, slope) with C8 scale and measured bound."""
    a = [mp.mpf(float(dtype(v))) for v in exact]
    args = ";".join(repr(float(v)) for v in a)
    o = route_o(a)
    with mp.workdps(120):
        s = route_s(a)
    assert (o is None) == (s is None), (name, o, s)
    if o is None or s is None:
        return [f"real_refract\t{name}.{w}\t{args}\tNoValue\t-\t-\t-\t-\t-" for w in NAMES]
    for p, q in zip(o, s, strict=True):
        assert abs(p - q) <= mp.mpf("1e-45") * max(1, abs(p)), (name, p, q)
    x = route_x(a)
    y = mirror(dtype, a)
    rows = []
    for i, w in enumerate(NAMES):
        scale = abs(o[i])
        for j, v in enumerate(a):
            h = mp.mpf("1e-20") * max(1, abs(v))
            lo, hi = (route_o([v + d if n == j else u for n, u in enumerate(a)]) for d in (-h, h))
            assert lo is not None and hi is not None, (name, j)
            scale += abs(v * (hi[i] - lo[i]) / (2 * h))
        scale = max(scale, mp.mpf("1e-100"))
        units = abs(mp.mpf(float(y[i])) - o[i]) / (mp.mpf(float(np.finfo(dtype).eps)) * scale)
        k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
        rows.append("\t".join(["real_refract", f"{name}.{w}", args, "-", repr(float(o[i])),
                               mp.nstr(o[i], 60), repr(float(scale)), str(k), repr(float(x[i]))]))
    return rows


def transfer_rows(dtype: type) -> list[str]:
    """Rows of real_transfer (d;y;tanU): O is y + d t, S is y + d sin U / cos U, X numpy."""
    rnd = np.random.default_rng(11)
    rows = []
    for i in range(20):
        a = [mp.mpf(float(dtype(float(rnd.choice([-3, -.5, 0, 1.25, 7])) + float(rnd.random())))),
             mp.mpf(float(dtype(rnd.uniform(-2, 2)))), mp.mpf(float(dtype(rnd.uniform(-2, 2))))]
        d, y, t = a
        o = y + d * t
        u = mp.atan(t)
        assert abs(o - (y + d * mp.sin(u) / mp.cos(u))) <= mp.mpf("1e-45") * max(1, abs(o))
        x = float(a[1]) + float(a[0]) * float(a[2])
        mirror = dtype(a[1]) + dtype(a[0]) * dtype(a[2])
        scale = abs(y) + abs(d * t) + abs(d * t)
        units = abs(mp.mpf(float(mirror)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * scale)
        k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
        rows.append("\t".join(["real_transfer", f"t{i}.height", ";".join(repr(float(v)) for v in a),
                               "-", repr(float(o)), mp.nstr(o, 60), repr(float(scale)), str(k),
                               repr(x)]))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            header = (f"# gen_real_ray.py 1.0; Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; "
                      f"{date}; O 60/S 120 digits\n"
                      "# |y-o| <= k eps scale; scale=|o|+sum|a do/da|; k power of two >=16, "
                      "4x float-mirror error; X numpy float64 angle form; S angle form\n"
                      "# function\tvariant\targs(c;n;n';y;tanU)\terror\to\to_dec\tscale\tk\tx\n")
            rows = [r for name, e in cases() for r in row_data(name, e, dtype)]
            rows += transfer_rows(dtype)
            (ROOT / "tests" / "data" / f"real_ray{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")
