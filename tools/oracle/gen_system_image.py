"""Generate system images and inverse cardinal matrices; independent 60-digit products."""
import argparse
import importlib.util
import math
import pathlib
import platform
from itertools import starmap

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
# Share the approved oracle dependency and matrix constructor in isolated (-I) runs.
spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if spec is None or spec.loader is None:
    message = "cannot load shared oracle formulas"
    raise SystemExit(message)
F = importlib.util.module_from_spec(spec)
spec.loader.exec_module(F)
mp = F.mp
Scalar = float | np.floating


def closed(i: int, a: list[Scalar], one: int | np.floating = 1) -> list[Scalar]:
    """Evaluate closed forms and the numpy typed mirror in identical operation order."""
    if i == 0:
        aa, b, c, d, s = a
        den = c * s + d
        return [-(aa * s + b) / den, (aa * d - b * c) / den]
    p, h, k, n, q = a
    r, c = n / q, -p / q
    aa, d = one - c * k, r + c * h
    return [aa, (aa * d - r) / c, c, d]


def propagation(s: Scalar) -> mp.matrix:
    """Build free propagation with the shared oracle's element definitions."""
    a = F.propagation_o([s])
    return mp.matrix([[a["a"], a["b"]], [a["c"], a["d"]]])


def independent(i: int, a: list[mp.mpf]) -> list[mp.mpf]:
    """Solve B'=0 by an explicit product; reconstruct via principal-plane translations."""
    if i == 0:
        m = mp.matrix([a[:2], a[2:4]]) * propagation(a[4])
        z = -m[0, 1] / mp.diff(lambda z: (propagation(z) * m)[0, 1], 0)
        return [z, (propagation(z) * m)[0, 0]]
    p, h, k, n, q = a
    m = propagation(-k) * mp.matrix([[1, 0], [-p / q, n / q]]) * propagation(h)
    return list(m)


def cases(i: int) -> list[tuple[list[Scalar], str]]:
    """Return twelve physical systems and eight errors per function and precision."""
    rows = []
    for j in range(12):
        n, q, g = mp.mpf(1), mp.mpf(1 + (j % 3) / 4), mp.mpf("1.5")
        t, p1, p2 = mp.mpf(j + 1) / 64, mp.mpf(j + 1) / 4, mp.mpf(2 - j) / 8
        m = (mp.matrix([[1, 0], [-p2 / q, g / q]]) * propagation(t)
             * mp.matrix([[1, 0], [-p1 / g, n / g]]))
        if i == 1:
            a = [-q * m[1, 0], (m[1, 1] - n / q) / m[1, 0],
                 (1 - m[0, 0]) / m[1, 0], n, q]
            assert all(starmap(mp.almosteq, zip(closed(i, a), list(m), strict=True)))
        else:
            if j < 4:
                m = mp.matrix([[1, 0], [-2, 1]])
            elif j >= 8:
                m = mp.matrix([[1, 0], [1, 1]]) * propagation(t) * mp.matrix([[1, 0], [-2, 1]])
            a = [*m, [mp.mpf("-0.5"), mp.mpf("0.25"), mp.mpf("0.50001"), mp.mpf(3)][j % 4]]
        rows.append((a, "-"))
    base: list[Scalar] = [1, 0, -2, 1, 1] if i == 0 else [2, 0, 0, 1, 1]
    errors = ([(j, math.nan, "m") for j in range(4)] +
              [(4, math.nan, "object_distance"), (4, math.inf, "object_distance"),
               (4, .5, "NoValue"), (0, 1e38, "NoValue")] if i == 0 else
              [(0, math.nan, "power"), (1, math.nan, "front_principal_point"),
               (2, math.inf, "back_principal_point"), (3, 0, "index_in"),
               (4, -1, "index_out"), (0, 0, "NoValue"),
               (1, 1e38, "NoValue"), (3, math.nan, "index_in")])
    for j, v, error in errors:
        a = base.copy()
        a[j] = v
        if error == "NoValue" and abs(v) > 1:
            a[0 if i == 1 else 4] = 1e38
        rows.append((a, error))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        with mp.workdps(60), np.errstate(all="ignore"):
            for i, name in enumerate(("system_image", "matrix_from_cardinal")):
                for inputs, error in cases(i):
                    a = [mp.mpf(float(dtype(float(v)))) for v in inputs]
                    # Range-overflow rows use each type's maximum finite input.
                    if error == "NoValue" and any(abs(v) > 1e30 for v in a):
                        limit = mp.mpf(float(np.finfo(dtype).max))
                        a = [limit if abs(v) > 1e30 else v for v in a]
                    prefix = [name, ";".join(repr(float(v)) for v in a), error]
                    if error != "-":
                        rows.append("\t".join([*prefix, "-", "-", "-", "-"]))
                        continue
                    o, x = closed(i, a), independent(i, a)
                    y = closed(i, [dtype(float(v)) for v in a], dtype(1))
                    scales, factors = [], []
                    for c, value in enumerate(o):
                        scale = abs(value) + sum(abs(v * mp.diff(
                            lambda z, j=j, i=i, a=a, c=c: closed(i, [
                                z if k == j else w for k, w in enumerate(a)])[c], v))
                                                for j, v in enumerate(a))
                        scale = max(scale, mp.mpf("1e-100"))
                        delta = abs(mp.mpf(float(y[c])) - value)
                        units = delta / (float(np.finfo(dtype).eps) * scale)
                        scales.append(scale)
                        factors.append(2 ** max(4, math.ceil(math.log2(max(1, float(4 * units))))))
                        assert abs(x[c] - value) <= mp.mpf("1e-50") * max(1, scale)
                    columns = [";".join(mp.nstr(v, 60) for v in vs)
                               for vs in (o, scales, factors, x)]
                    rows.append("\t".join([*prefix, *columns]))
        header = (f"# gen_system_image.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; O/X 60 digits\n"
                  "# |y-o| <= k eps scale; scale=|o|+sum|a do/da|, floor 1e-100; "
                  "k>=16, 4x numpy mirror error\n"
                  "# function\targs\terror\to\tscale\tk\tx (independent matrix products)\n")
        path = ROOT / f"tests/data/system_image{suffix}.tsv"
        path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
