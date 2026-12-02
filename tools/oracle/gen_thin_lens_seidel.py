"""Generate thin-lens forms with independent two-surface validation at 60 digits."""
import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
FORMULAS = importlib.import_module("formulas")
FIELDS = ["spherical", "coma", "astigmatism", "petzval", "distortion"]


def forms(a: list) -> list:
    """Evaluate closed forms with positive coma for the crate's invariant."""
    p, n, x, y, h, lag = a
    d, hp = n-1, h*h*p
    bracket = (n/d)**2 + (n+2)/(n*d*d)*x*x + 4*(n+1)/(n*d)*x*y + (3*n+2)/n*y*y
    return [hp*hp*p*(bracket/4), hp*p*lag/2*((n+1)/(n*d)*x+(2*n+1)/n*y),
            lag*lag*p, lag*lag*p/n, p*0]


def best(a: list) -> list:
    """Prescribed stationary shape, factored to avoid squaring the index."""
    n, y = a
    return [-((n-1)*((n+1)/(n+2))*y)*2]


def surfaces(a: list, *, condition: bool = False) -> list:
    """Route S: surface forms and paraxial refraction, without closed lens forms."""
    p, n, x, y, h, lag = a
    c1, c2 = (x+1)*p/(2*(n-1)), (x-1)*p/(2*(n-1))
    u, ub = h*p*(1+y)/2, lag/h
    first = FORMULAS.seidel_o([c1, mp.mpf(1), n, h, u, mp.mpf(0), ub])
    up = (u-h*c1*(n-1))/n
    second = FORMULAS.seidel_o([c2, n, mp.mpf(1), h, up, mp.mpf(0), ub/n])
    return [abs(first[f])+abs(second[f]) if condition else first[f]+second[f] for f in FIELDS]


def rows(a: list, dtype: type, *, stationary: bool = False) -> list[str]:
    """Derive sensitivity bounds and compare independent routes before writing."""
    typed = [dtype(v) for v in a]
    am = [mp.mpf(float(v)) for v in typed]
    fn = best if stationary else forms
    oracle, mirror = fn(am), fn(typed)
    cross = fn([np.float64(v) for v in typed])
    if not stationary:
        assert all(abs(o-s) <= mp.mpf("1e-55")*max(1, abs(o))
                   for o, s in zip(oracle, surfaces(am), strict=True))
    conditioning = [mp.mpf(0)] if stationary else surfaces(am, condition=True)
    result = []
    for i, value in enumerate(oracle):
        scale = abs(value) + sum(abs(v*mp.diff(
            lambda t, j=j, i=i: fn([t if k == j else b for k, b in enumerate(am)])[i], v))
            for j, v in enumerate(am))
        error = abs(mp.mpf(float(mirror[i]))-value)
        eps = mp.mpf(float(np.finfo(dtype).eps))
        k = max(16, math.ceil(4*error/(eps*scale))) if scale else 16
        assert abs(mp.mpf(float(cross[i]))-value) <= mp.mpf("1e-6")*max(scale, 1)
        result.append("\t".join([
            "best_form_shape" if stationary else "thin_lens_seidel",
            "-" if stationary else FIELDS[i], ";".join(repr(float(v)) for v in typed),
            "-", repr(float(value)), mp.nstr(value, 30), repr(float(scale)), str(k),
            repr(float(cross[i])), repr(float(scale+conditioning[i]))]))
    return result


def errors(dtype: type) -> list[str]:
    """Invalid arguments, precedence and finite inputs producing overflow."""
    huge = float(np.finfo(dtype).max)
    bad = []
    names = ["power", "lens_index", "shape", "position", "height", "lagrange"]
    for i, name in enumerate(names):
        for v in [float("nan"), float("inf"), -float("inf")]:
            a = [1, 1.5, 0, 0, 1, 1]
            a[i] = v
            bad.append(("thin_lens_seidel", a, name))
    for i, v in [(0, 0), (0, -0.0), (1, 1), (1, 0), (1, -1)]:
        a = [1, 1.5, 0, 0, 1, 1]
        a[i] = v
        bad.append(("thin_lens_seidel", a, names[i]))
    bad.append(("thin_lens_seidel", [huge, 1.5, 0, 0, 1, 1], "NoValue"))
    bad.extend(("best_form_shape", [v, float("nan")], "lens_index")
               for v in [float("nan"), float("inf"), -float("inf"), 1, 0, -1])
    bad.extend(("best_form_shape", [1.5, v], "position")
               for v in [float("nan"), float("inf"), -float("inf")])
    bad.append(("best_form_shape", [huge, huge], "NoValue"))
    return ["\t".join([fn, "-", ";".join(str(v) for v in a), err, "-", "-", "-", "-", "-"])
            for fn, a, err in bad]


def generate(date: str, dtype: type, suffix: str) -> None:
    """Write reproducible inputs, oracle values and per-component bounds."""
    output = [f"# gen_thin_lens_seidel.py v1; date {date}; Python {platform.python_version()}",
              f"# mpmath {mp.__version__}; numpy {np.__version__}; 60 digits; {dtype.__name__}",
              "# O: closed forms; S: two zero-gap surface sums at 60 digits; X: numpy float64",
              "# bound: abs(y-o)<=k eps scale; scale=abs(o)+sum(abs(a do/da))",
              "# k=max(16,ceil(4 mirror_error/(eps scale))); eps=2^-52 or 2^-23",
              "# P: abs(surface_sum-o)<=k eps p_scale; p_scale=scale+abs(surface1)+abs(surface2)",
              "# function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\tp_scale"]
    for i in range(120):
        a = [(-1 if i % 2 else 1)*0.125, 1.4+(i % 6)*0.1,
             -3+(i % 7), -2+(i // 7 % 5), (-1 if i % 4 else 1)*(0.5+(i % 3)*0.25),
             (-1 if i % 3 else 1)*0.125]
        output += rows(a, dtype)
        output += rows([a[1], a[3]], dtype, stationary=True)
    for a in [[float(np.finfo(dtype).max), 0], [float(np.finfo(dtype).max), 1e-30],
              [float(np.nextafter(dtype(1), dtype(2))), 2], [1.5, -0.0]]:
        output += rows(a, dtype, stationary=True)
    output += errors(dtype)
    (ROOT/"tests"/"data"/f"thin_lens_seidel{suffix}.tsv").write_text(
        "\n".join(output)+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, np.float64, "")
    generate(args.date, np.float32, "_f32")
