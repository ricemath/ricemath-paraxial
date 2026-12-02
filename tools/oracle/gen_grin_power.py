"""Generate GRIN and repeated-system matrices: O 60 digits, independent X, typed mirror."""
import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
from scipy.linalg import expm

ROOT = pathlib.Path(__file__).resolve().parents[2]


def closed(a: list[mp.mpf]) -> mp.matrix:
    """High-precision GRIN closed form, with its zero-gradient limit."""
    length, g = a
    x = length * g
    return mp.matrix([[mp.cos(x), length * mp.sinc(x)], [-g * mp.sin(x), mp.cos(x)]])


def product(s: np.ndarray, f: np.ndarray) -> np.ndarray:
    """Typed mirror of the four scalar products, without fused operations."""
    a, b, c, d = s.flat
    e, f, g, h = f.flat
    return np.array([[a * e + b * g, a * f + b * h],
                     [c * e + d * g, c * f + d * h]], dtype=s.dtype)


def mirror(a: list[float], n: int, dtype: type) -> np.ndarray:
    """Follow the stated Rust order, rounding each operation in the target type."""
    if len(a) == 2:
        length, g = map(dtype, a)
        if g == 0:
            return np.array([[1, length], [0, 1]], dtype=dtype)
        x = g * length
        if not np.isfinite(x):
            return np.full((2, 2), np.nan, dtype=dtype)
        s, c = dtype(math.sin(float(x))), dtype(math.cos(float(x)))
        sinc = dtype(1) - x * x / dtype(6) if abs(x) < dtype(1e-4) else s / x
        return np.array([[c, length * sinc], [-g * s, c]], dtype=dtype)
    p, r = np.array(a, dtype=dtype).reshape(2, 2), np.eye(2, dtype=dtype)
    if n == 1:
        return p
    while n:
        if n & 1:
            r = product(p, r)
        n >>= 1
        if n:
            p = product(p, p)
    return r


def references(a: list[mp.mpf], n: int) -> tuple[mp.matrix, np.ndarray | mp.matrix]:
    """O uses repeated high-precision products; X uses expm or Sylvester/NumPy."""
    if len(a) == 2:
        length, g = map(float, a)
        return closed(a), expm(np.array([[0, length], [-g * g * length, 0]]))
    m = mp.matrix([a[:2], a[2:]])
    o = mp.eye(2)
    for _ in range(n):
        o = m * o
    if n == 0:
        x = mp.eye(2)
    elif mp.det(m) == 1:
        t = (m[0, 0] + m[1, 1]) / 2
        u, v = mp.mpf(0), mp.mpf(1)
        for _ in range(n - 1):
            u, v = v, 2 * t * v - u
        x = v * m - u * mp.eye(2)
    else:
        x = np.linalg.matrix_power(np.array(a, dtype=float).reshape(2, 2), n)
    return o, x


def encode(values: object) -> str:
    """Round matrix entries to portable binary64 decimal strings."""
    return ";".join(repr(float(v)) for v in values)


def conditioned(a: list[mp.mpf], n: int) -> tuple[mp.matrix, mp.mpf]:
    """C8 scale from derivatives of the closed form or matrix polynomial."""
    def formula(*b: mp.mpf) -> mp.matrix:
        return closed(list(b)) if len(b) == 2 else mp.matrix([b[:2], b[2:]]) ** n
    o = formula(*a)
    derivatives = [mp.diff(formula, a, tuple(int(k == j) for k in range(len(a))))
                   for j in range(len(a))]
    scale = max(abs(v) + sum(abs(a[j] * d[divmod(i, 2)])
                            for j, d in enumerate(derivatives)) for i, v in enumerate(o))
    return o, max(scale, mp.mpf(1))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    grin = [(0, 2), (2, 0), (-2, 0), (1, 1e-9), (1, 1e-6), (1, 9e-5), (1, 1e-4),
            (1, 0.1), (1, 1), (1, 3), (1, 10), (1, 20), (-1, 2), (1e-30, 1e-30),
            (1e9, 1e-9), (1e-9, 1e9), (float("nan"), -1), (1, -1), (1, float("inf"))]
    powers = [([1, 0.25, 0, 1], n) for n in [0, 1, 2, 7, 1000]]
    powers += [(m, n) for m in [[0, 1, -1, 0], [1, 0.25, -0.25, 0.9375],
                               [1, 0.5, -0.5, 1], [2, 1, 1, 1]] for n in [1, 3, 20]]
    powers += [([float("nan"), 0, 0, 1], 0), ([1, float("inf"), 0, 1], 1),
               ([1e30, 0, 0, 1e30], 1000)]
    with mp.workdps(60), np.errstate(all="ignore"):
        for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
            cases = [("grin_medium", a, 0) for a in [*grin, (np.finfo(dtype).max, 2)]]
            cases += [("matrix_power", a, n) for a, n in powers]
            rows = []
            for fn, raw, n in cases:
                a = [mp.mpf(float(dtype(v))) for v in raw]
                names = ["length", "gradient"] if len(a) == 2 else ["m"] * 4
                error = next((name for name, v in zip(names, a, strict=True)
                              if not mp.isfinite(v) or (name == "gradient" and v < 0)), "-")
                prefix = [fn, encode(a), str(n)]
                if error == "-":
                    y = mirror(list(map(float, a)), n, dtype)
                    if not np.isfinite(y).all():
                        error = "NoValue"
                if error != "-":
                    rows.append("\t".join([*prefix, error, "-", "-", "-", "-"]))
                    continue
                o, x = references(a, n)
                _, scale = conditioned(a, n)
                units = max(abs(mp.mpf(float(v)) - o[divmod(i, 2)])
                            for i, v in enumerate(y.flat)) / (float(np.finfo(dtype).eps) * scale)
                k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
                rows.append("\t".join([*prefix, "-", encode(o), repr(float(scale)), str(k),
                                       encode(np.asarray(x.tolist(), dtype=float).flat)]))
            header = (f"# gen_grin_power.py 1.0; Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; O/X 60 digits\n"
                      "# X expm/NumPy float64 or Chebyshev 60 digits; |y-o|<=k eps scale; "
                      "scale=max fields (|o|+sum|a do/da|), floor 1; k>=16, 4x mirror error\n")
            path = ROOT / "tests/data" / f"grin_power{suffix}.tsv"
            path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
