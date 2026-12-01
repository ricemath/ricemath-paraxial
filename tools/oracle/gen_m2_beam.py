"""Generate M2/mode data: python -I tools/oracle/gen_m2_beam.py --date YYYY-MM-DD."""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = ("rayleigh_range_m2", "divergence_half_angle_m2",
             "gouy_phase_hermite_gauss", "gouy_phase_laguerre_gauss")


def cases(*, mode: bool) -> list:
    """Cover Gaussian hard ratios, M2 near one, orders 0..40 and integer limits."""
    if mode:
        return [(r, z, i, (40 - i) // 2) for i in range(41)
                for r, z in [(1, 0), (1, -1), (1e-25, 1e-25), (1, 1e20)]] + [
                    (1, 1, 0, 0), (1, -0.0, 0, 0), (1, -1e25, 40, -40),
                    (1, 1, 4294967295, 2147483647),
                    (1, 1, 0, -2147483648)]
    return [(w, lam, n, m2) for m2 in (1, 1 + 2**-40, 1.3, 50)
            for w, lam, n in [(1e-3, 1e-6, 1), (1, 1, 1.5), (1e-20, 1e-20, 1),
                              (1e-10, 1e10, 2), (1e10, 1e-10, 1), (1e-12, 1e-6, 1)]]


def oracle(function: str, a: list) -> mp.mpf:
    """Route O: closed forms at 60 digits; mode orders are discrete parameters."""
    w, lam, n, m2 = a
    if function == FUNCTIONS[0]:
        return mp.pi * n * w**2 / (m2 * lam)
    if function == FUNCTIONS[1]:
        return m2 * lam / (mp.pi * n * w)  # Paraxial small angle, in radians.
    order = n + m2 + 1 if function == FUNCTIONS[2] else 2 * n + abs(m2) + 1
    return order * mp.atan2(lam, w)


def mirror(function: str, a: list, dtype: type) -> np.floating:
    """Float mirror for k; numpy float64 textbook form is separate route X."""
    w, lam, n, m2 = map(dtype, a)
    k = dtype(np.pi) * n
    if function == FUNCTIONS[0]:
        return ((k * w) * (w / lam)) / m2
    if function == FUNCTIONS[1]:
        return (m2 * lam) / (k * w)
    order = a[2] + a[3] + 1 if function == FUNCTIONS[2] else 2 * a[2] + abs(a[3]) + 1
    return dtype(order) * np.arctan2(lam, w)


def row(function: str, variant: str, inputs: tuple, dtype: type) -> str:
    """Emit C9 columns, type-rounded inputs and derivative scale with measured k."""
    mode = function in FUNCTIONS[2:]
    a = [mp.mpf(float(dtype(v))) if not mode or i < 2 else mp.mpf(v)
         for i, v in enumerate(inputs)]
    args = ";".join(str(int(v)) if mode and i >= 2 else repr(float(v))
                    for i, v in enumerate(a))
    names = ("rayleigh_range", "z") if mode else ("waist_radius", "wavelength", "index", "m2")
    error = next((name for i, name in enumerate(names)
                  if not mp.isfinite(a[i]) or ((i != 1 or not mode) and a[i] <= 0)
                  or (name == "m2" and a[i] < 1)), None)
    if error:
        return f"{function}\t{variant}\t{args}\t{error}\t-\t-\t-\t-\t-"
    o = oracle(function, a)
    scale = abs(o) + sum(abs(a[j] * mp.diff(
        lambda v, j=j: oracle(function, [v if i == j else x for i, x in enumerate(a)]), a[j]))
        for j in range(2 if mode else 4))
    scale = max(scale, mp.mpf("1e-100"))
    y = mirror(function, a, dtype)
    # X: float64 textbook formulas, with no call to the float mirror or Rust.
    w, lam, n, m2 = map(float, a)
    x = (np.pi * n * w**2 / (m2 * lam) if function == FUNCTIONS[0] else
         m2 * lam / (np.pi * n * w) if function == FUNCTIONS[1] else
         (n + m2 + 1 if function == FUNCTIONS[2] else 2 * n + abs(m2) + 1)
         * np.arctan2(lam, w))
    units = abs(mp.mpf(float(y)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * scale)
    k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
    return "\t".join([function, variant, args, "-", repr(float(o)), mp.nstr(o, 60),
                      repr(float(scale)), str(k), repr(float(x))])


def generate(date: str) -> None:
    """Write both precisions, including invalid inputs and input-check precedence."""
    with mp.workdps(60), np.errstate(all="ignore"):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            rows = []
            for function in FUNCTIONS:
                mode = function in FUNCTIONS[2:]
                valid = [a for a in cases(mode=mode) if function != FUNCTIONS[2] or a[3] >= 0]
                rows.extend(row(function, f"case{i}", a, dtype) for i, a in enumerate(valid))
                for j in range(2 if mode else 4):
                    for bad in (0, -1, float("nan"), float("inf"), -float("inf")):
                        if mode and j == 1 and math.isfinite(bad):
                            continue
                        a = [1, 1, 1, 1]
                        a[j] = bad
                        rows.append(row(function, f"invalid{j}.{bad}", tuple(a), dtype))
                if not mode:
                    rows.append(row(function, "below_one", (1, 1, 1, .999), dtype))
            header = (f"# gen_m2_beam.py 1.0; Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; O 60 digits\n"
                      "# |y-o| <= k eps scale; scale=|o|+sum|a do/da| over continuous inputs; "
                      "floor 1e-100; k power of two >=16, 4x float-mirror error\n"
                      "# X numpy float64; divergence uses the paraxial (small angle) form\n"
                      "# function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n")
            (ROOT / "tests/data" / f"m2_beam{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
