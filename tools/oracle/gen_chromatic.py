"""Generate synthetic chromatic data with O/S (60 digits), X and float mirrors."""
import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAMES = (("index_d", "index_f", "index_c"),
         ("index_short", "index_long", "index_f", "index_c"),
         ("focal_length", "abbe"), ("power", "abbe_1", "abbe_2"),
         ("focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"))
FUNCTIONS = ("abbe_number", "partial_dispersion", "axial_colour",
             "achromat_powers", "secondary_spectrum")


def form(i: int, a: list, component: int) -> mp.mpf | np.floating:
    """Route O and typed mirror: the specified closed forms, no Rust calls."""
    if i == 0:
        d, f, c = a
        return (d - type(d)(1)) / (f - c)
    if i == 1:
        s, long, f, c = a
        return (s - long) / (f - c)
    if i == 2:
        f, v = a
        return f / v
    if i == 3:
        p, v, w = a
        return p * v / (v - w) if component == 1 else -p * w / (v - w)
    f, p, v, q, w = a
    return f * (p - q) / (v - w)


def independent(i: int, a: list, component: int) -> np.float64:
    """Route X: numpy float64 using reciprocal dispersion and solved linear system."""
    b = list(map(np.float64, a))
    if i == 0:
        d, f, c = b
        return (d - 1) * np.reciprocal(f - c)
    if i == 1:
        s, long, f, c = b
        return (s - long) * np.reciprocal(f - c)
    if i == 2:
        f, v = b
        return f * np.reciprocal(v)
    if i == 3:
        p, v, w = b
        return np.linalg.solve([[1, 1], [1 / v, 1 / w]], [p, 0])[component - 1]
    f, p, v, q, w = b
    return f * ((p - q) * np.reciprocal(v - w))


def secondary_checks() -> None:
    """Route S: exact lens powers linearized at d; doublet linear equations."""
    for v in range(20, 96):
        f, d, shape = mp.mpf(2), mp.mpf("1.5"), mp.mpf(1)
        delta = (d - 1) / v
        # Exact f_C-f_F has positive sign. Its first-order term is f/V;
        # finite dispersion also contains higher-order terms, absent from the API.
        def gap(t: mp.mpf, d: mp.mpf = d, delta: mp.mpf = delta,
                shape: mp.mpf = shape) -> mp.mpf:
            return (1 / ((d - t * delta / 2 - 1) * shape)
                    - 1 / ((d + t * delta / 2 - 1) * shape))
        assert mp.almosteq(mp.diff(gap, 0), f / v)
        w = mp.mpf(115 - v)
        if w != v:
            p1, p2 = mp.lu_solve([[1, 1], [1 / mp.mpf(v), 1 / w]], [1, 0])
            assert abs(p1 - form(3, [mp.mpf(1), mp.mpf(v), w], 1)) < mp.mpf("1e-55")
            assert abs(p1 + p2 - 1) < mp.mpf("1e-55")
            assert abs(p1 / v + p2 / w) < mp.mpf("1e-55")


def row(i: int, inputs: tuple | list, dtype: type, component: int = 1) -> str:
    """C9 columns with rounded inputs, derivative scale and measured k >=16."""
    a = [mp.mpf(float(dtype(v))) for v in inputs]
    error = next((name for name, v in zip(NAMES[i], a, strict=True)
                  if not mp.isfinite(v) or (name.startswith("index") and v <= 0)
                  or (name in ("focal_length", "power", "abbe", "abbe_1", "abbe_2")
                      and v == 0)), "-")
    if error == "-" and i < 2 and a[-1] == a[-2]:
        error = "index_c"
    if error == "-" and i in (3, 4) and a[-1] == a[-2 if i == 3 else -3]:
        error = "abbe_2"
    prefix = [FUNCTIONS[i], str(component), ";".join(repr(float(v)) for v in a)]
    if error != "-":
        return "\t".join([*prefix, error, *(["-"] * 5)])
    o = form(i, a, component)
    y = form(i, list(map(dtype, map(float, a))), component)
    if not math.isfinite(float(dtype(float(o)))) or not np.isfinite(y):
        return "\t".join([*prefix, "NoValue", *(["-"] * 5)])
    scale = abs(o) + sum(abs(v * mp.diff(lambda t, j=j: form(
        i, [t if k == j else x for k, x in enumerate(a)], component), v))
        for j, v in enumerate(a))
    scale = max(scale, mp.mpf("1e-100"))
    units = abs(mp.mpf(float(y)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * scale)
    k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
    return "\t".join([*prefix, "-", repr(float(o)), mp.nstr(o, 60),
                      repr(float(scale)), str(k), repr(float(independent(i, a, component)))])


def generate(date: str) -> None:
    """Generate made-up indices, signed powers, equal dispersions and errors."""
    with mp.workdps(60), np.errstate(all="ignore"):
        secondary_checks()
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            rows = []
            for i, names in enumerate(NAMES):
                for j in range(10):
                    v, w = 20 + 7.5 * j, 95 - 5 * j
                    d, delta = 1.4 + j / 100, (0.4 + j / 100) / v
                    a = ((d, d + delta / 2, d - delta / 2),
                         (d + delta / 3, d - delta / 4, d + delta / 2, d - delta / 2),
                         ((-1)**j * (j + 1), v), ((-1)**j * (j + 1), v, w),
                         (j + 1, 0.5 + j / 100, v, 0.5, w))[i]
                    rows.extend(row(i, a, dtype, c) for c in ((1, 2) if i == 3 else (1,)))
                base = [(1.5, 1.51, 1.49), (1.5, 1.4, 1.51, 1.49),
                        (1, 50), (1, 60, 30), (1, .5, 60, .4, 30)][i]
                for j, name in enumerate(names):
                    bads = [float("nan"), float("inf"), -float("inf")]
                    if name.startswith(("index", "abbe")) or name in ("focal_length", "power"):
                        bads += [0]
                    for bad in bads:
                        a = list(base)
                        a[j] = bad
                        rows.append(row(i, a, dtype))
                a = list(base)
                if i < 2 or i in (3, 4):
                    a[-1] = a[-2 if i != 4 else -3]
                    rows.append(row(i, a, dtype))
                a = list(base)
                a[0] = float(np.finfo(dtype).max)
                if i == 2:
                    a[1] = .5
                if i == 4:
                    a[1] = 100
                rows.append(row(i, a, dtype))
            header = (f"# gen_chromatic.py 1.0; Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; O/S 60 digits\n"
                      "# |y-o| <= k eps scale; scale=|o|+sum|a do/da|; floor 1e-100; "
                      "k>=16, 4x numpy typed-mirror error\n"
                      "# X numpy float64; S first-order lens gap and solved doublet\n"
                      "# function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n")
            (ROOT / "tests/data" / f"chromatic{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
