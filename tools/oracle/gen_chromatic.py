"""Generate synthetic chromatic data with O/S (60 digits), X and float mirrors."""
import argparse
import importlib.util
import math
import pathlib
import platform

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
# Load the shared oracle by path so the documented isolated (-I) run works.
spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if spec is None or spec.loader is None:
    message = "cannot load shared oracle formulas"
    raise SystemExit(message)
F = importlib.util.module_from_spec(spec)
spec.loader.exec_module(F)
mp = F.mp
NAMES = (("index_d", "index_f", "index_c"),
         ("index_short", "index_long", "index_f", "index_c"),
         ("focal_length", "abbe"), ("power", "abbe_1", "abbe_2"),
         ("focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"))
FUNCTIONS = ("abbe_number", "partial_dispersion", "axial_colour",
             "achromat_powers", "secondary_spectrum")


def form(i: int, a: list, component: int) -> mp.mpf | np.floating:
    """Route O and typed mirror: the specified closed forms, no Rust calls."""
    if i == 0:
        return (a[0] - type(a[0])(1)) / (a[1] - a[2])
    if i == 1:
        return (a[0] - a[1]) / (a[2] - a[3])
    if i == 2:
        return a[0] / a[1]
    if i == 3:
        return a[0] * (a[1] if component == 1 else -a[2]) / (a[1] - a[2])
    return a[0] * (a[1] - a[3]) / (a[2] - a[4])




if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60), np.errstate(all="ignore"):
        # Route S: derivative of exact thin-lens colour at zero dispersion (K=1).
        for v in range(20, 96):
            delta = mp.mpf("0.5") / v
            assert mp.almosteq(mp.diff(
                lambda t, delta=delta: (1 / (mp.mpf("0.5") - t * delta / 2)
                                       - 1 / (mp.mpf("0.5") + t * delta / 2)),
                0), mp.mpf(2) / v)
            w = mp.mpf(115 - v)
            if w != v:
                p1, p2 = mp.lu_solve([[1, 1], [1 / mp.mpf(v), 1 / w]], [1, 0])
                assert abs(p1 - form(3, [mp.mpf(1), mp.mpf(v), w], 1)) < mp.mpf("1e-55")
                # Shared independent interface trace verifies the contact-doublet power.
                c = F.thin_lens_s([1 / p1])["c"] + F.thin_lens_s([1 / p2])["c"]
                assert abs(c + 1) < mp.mpf("1e-55")
                assert abs(p1 + p2 - 1) < mp.mpf("1e-55")
                assert abs(p1 / v + p2 / w) < mp.mpf("1e-55")
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            cases = []
            for i, names in enumerate(NAMES):
                for j in range(10):
                    v, w = (-1)**j * (20 + 7.5 * j), 95 - 5 * j
                    d, delta = 1.4 + j / 100, (0.4 + j / 100) / v
                    a = ((d, d + delta / 2, d - delta / 2),
                         (d + delta / 3, d - delta / 4, d + delta / 2, d - delta / 2),
                         ((-1)**j * (j + 1), v), ((-1)**j * (j + 1), v, w),
                         ((-1)**j * (j + 1), 0.5 + j / 100, v, 0.5, w))[i]
                    cases.extend((i, a, c) for c in ((1, 2) if i == 3 else (1,)))
                base = [(1.5, 1.51, 1.49), (1.5, 1.4, 1.51, 1.49),
                        (1, 50), (1, 60, 30), (1, .5, 60, .4, 30)][i]
                for j, name in enumerate(names):
                    bads = [float("nan"), float("inf"), -float("inf")]
                    if name.startswith(("index", "abbe")) or name in ("focal_length", "power"):
                        bads += [0, -0.0]
                    if name.startswith("index"):
                        bads += [-1]
                    for bad in bads:
                        a = list(base)
                        a[j] = bad
                        cases.append((i, a, 1))
                cases.append((i, [0] * len(names), 1))  # First-invalid precedence.
                a = list(base)
                if i != 2:
                    a[-1] = a[-2 if i != 4 else -3]
                    cases.append((i, a, 1))
                a = list(base)
                a[0] = float(np.finfo(dtype).max)
                a[1] = .5 if i == 2 else 100 if i == 4 else a[1]
                cases.append((i, a, 1))
            rows = []
            # Encode every rounded-input case with its measured O/X error bound.
            for i, inputs, component in cases:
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
                    rows.append("\t".join([*prefix, error, *(["-"] * 5)]))
                    continue
                o = form(i, a, component)
                y = form(i, list(map(dtype, map(float, a))), component)
                if not math.isfinite(float(dtype(float(o)))) or not np.isfinite(y):
                    rows.append("\t".join([*prefix, "NoValue", *(["-"] * 5)]))
                    continue
                scale = abs(o) + sum(abs(v * mp.diff(
                    lambda t, j=j, i=i, a=a, component=component: form(
                        i, [t if k == j else x for k, x in enumerate(a)], component), v))
                    for j, v in enumerate(a))
                scale = max(scale, mp.mpf("1e-100"))
                units = abs(mp.mpf(float(y)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * scale)
                k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
                b = np.asarray(list(map(float, a)), dtype=np.float64)
                if i == 3:
                    matrix = np.asarray([[1.0, 1.0], [1 / b[1], 1 / b[2]]], dtype=np.float64)
                    rhs = np.asarray([b[0], 0.0], dtype=np.float64)
                    x = np.linalg.solve(matrix, rhs)[component - 1]
                else:
                    numerator, denominator = ((b[0] - 1, b[1] - b[2]) if i == 0 else
                                              (b[0] - b[1], b[2] - b[3]) if i == 1 else
                                              (b[0], b[1]) if i == 2 else
                                              (b[0] * (b[1] - b[3]), b[2] - b[4]))
                    x = (b[0] * ((b[1] - b[3]) * np.reciprocal(b[2] - b[4])) if i == 4 else
                         numerator * np.reciprocal(denominator))
                rows.append("\t".join([*prefix, "-", repr(float(o)), mp.nstr(o, 60),
                                      repr(float(scale)), str(k), repr(float(x))]))
            header = (f"# gen_chromatic.py 1.0; Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; O/S 60 digits\n"
                      "# |y-o| <= k eps scale; scale=|o|+sum|a do/da|; floor 1e-100; "
                      "k>=16, 4x numpy typed-mirror error\n"
                      "# X numpy float64; S first-order lens gap and solved doublet\n"
                      "# function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n")
            (ROOT / "tests/data" / f"chromatic{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")
