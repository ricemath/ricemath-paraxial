"""Generate round-trip fixtures: python -I tools/oracle/gen_round_trip.py --date YYYY-MM-DD."""

import argparse
import importlib
import importlib.util
import math
import pathlib
import platform
from collections.abc import Iterator

import numpy as np

# The optional oracle dependencies are required only when running this generator.
mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if spec is None or spec.loader is None:
    msg = "cannot load the shared oracle formulas"
    raise SystemExit(msg)
F = importlib.util.module_from_spec(spec)
spec.loader.exec_module(F)
FUNCTIONS = ("round_trip_stability", "round_trip_q", "round_trip_gouy")

def cases() -> Iterator[tuple[str, mp.matrix]]:
    """Yield determinant-one two-mirror, ring, guide, marginal and scaled matrices."""
    for i, (length, c1, c2) in enumerate([(1, .5, .5), (1, 0, .5), (1, 1e-9, 1e-9),
                                    (2, 1e-12, 1e-12), (1, .9, .9), (1, 1.9, 1.9),
                                    (.3, 2, 0), (1e-6, 5e5, 5e5), (.25, 1, 2)]):
        propagation = F._mat(list(F.propagation_o([mp.mpf(length)]).values()))
        yield f"mirrors{i}", (F._mat(list(F.curved_mirror_o([mp.mpf(c1)]).values())) * propagation
            * F._mat(list(F.curved_mirror_o([mp.mpf(c2)]).values())) * propagation)
    ring = mp.eye(2)
    for curvature, length in ((.2, .3), (.3, .4), (.4, .5)):
        ring *= (F._mat(list(F.curved_mirror_o([mp.mpf(curvature)]).values()))
                 * F._mat(list(F.propagation_o([mp.mpf(length)]).values())))
    yield "ring", ring
    propagation = F._mat(list(F.propagation_o([mp.mpf(.5)]).values()))
    yield "guide", propagation * F._mat(list(F.curved_mirror_o([mp.mpf(.5)]).values())) * propagation
    for sign in (-1, 1):
        t = sign * (1 - mp.mpf(2) ** -30)
        yield f"edge{sign}", mp.matrix([[t, 1], [t * t - 1, t]])
    for scale in (mp.mpf("1e-12"), mp.mpf("1e12")):
        yield f"scale{scale}", mp.matrix([[.5, scale], [-mp.mpf(".75") / scale, .5]])
    for i, matrix in enumerate([[[1, 0], [0, 1]], [[-1, 1], [0, -1]],
                                [[2, 1], [3, 2]], [[-2, -1], [-3, -2]],
                                [[.5, 0], [0, 2]], [[0, 0], [0, 0]]]):
        yield f"error{i}", mp.matrix(matrix)

def oracle(a: list[mp.mpf]) -> list[mp.mpf]:
    """Route O: closed forms at 60 digits, independent of Rust."""
    A, B, _, D = a
    t = (A + D) / 2
    s = mp.sqrt(1 - t * t)
    q = 1 / ((D - A) / (2 * B) - mp.j * s / abs(B))
    phase = mp.acos(t)
    return [t, q.real, q.imag, phase if B > 0 else 2 * mp.pi - phase]

def independent(a: list[mp.mpf], expected: list[mp.mpf]) -> None:
    """Route S: solve the complex fixed-point equation at 150 digits."""
    with mp.workdps(150):
        A, B, C, D = a
        guess = mp.mpc(expected[1], expected[2])
        q = mp.findroot(lambda z: (A * z + B) / (C * z + D) - z,
                        (guess * mp.mpc(.9, .1), guess * mp.mpc(1.1, -.1)),
                        tol=mp.mpf("1e-130"), maxsteps=100)
        assert abs(q - guess) <= mp.mpf("1e-50") * max(abs(q), 1)

def mirror(a: list[mp.mpf], dtype: type) -> list:
    """Float mirror of the stable method, used only to measure k."""
    A, B, _, D = map(dtype, a)
    t = A * dtype(.5) + D * dtype(.5)
    s = np.sqrt((dtype(1) - t) * (dtype(1) + t))
    h = D * dtype(.5) - A * dtype(.5)
    norm = np.hypot(h, s)
    phase = np.arctan2(s, t)
    return [t, (B / norm) * (h / norm), (abs(B) / norm) * (s / norm),
            phase if B > 0 else dtype(2) * dtype(np.pi) - phase]

def component(a: list[mp.mpf], i: int) -> mp.mpf | mp.mpc:
    """Treat q as complex so both fields share the C8 condition scale."""
    o = oracle(a)
    return mp.mpc(o[1], o[2]) if i in (1, 2) else o[i]

def row_data(name: str, matrix: mp.matrix, dtype: type) -> list[str]:
    """Return rows with C9 columns and C8 derivative scales and measured bounds."""
    a = [mp.mpf(float(dtype(matrix[i, j]))) for i, j in ((0, 0), (0, 1), (1, 0), (1, 1))]
    args = ";".join(repr(float(v)) for v in a)
    if abs((a[0] + a[3]) / 2) >= 1 or not a[1]:
        return [f"{f}\t{name}\t{args}\tNoValue\t-\t-\t-\t-\t-" for f in FUNCTIONS]
    o = oracle(a)
    y = mirror(a, dtype)
    # Route X uses numpy float64 textbook forms, separate from the float mirror.
    A, B, _, D = map(float, a)
    t = (A + D) / 2
    q = 1 / complex((D - A) / (2 * B), -np.sqrt(1 - t * t) / abs(B))
    phase = np.arccos(t)
    x = [t, q.real, q.imag, phase if B > 0 else 2 * np.pi - phase]
    rows = []
    for i, (function, field) in enumerate([(FUNCTIONS[0], ""), (FUNCTIONS[1], ".re"),
                                           (FUNCTIONS[1], ".im"), (FUNCTIONS[2], "")]):
        scale = abs(component(a, i)) + sum(abs(v * mp.diff(lambda z, j=j, i=i: component(
            [z if n == j else w for n, w in enumerate(a)], i), v)) for j, v in enumerate(a))
        scale = max(scale, mp.mpf("1e-100"))
        units = abs(mp.mpf(float(y[i])) - o[i]) / (mp.mpf(float(np.finfo(dtype).eps)) * scale)
        k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
        rows.append("\t".join([function, name + field, args, "-", repr(float(o[i])),
                               mp.nstr(o[i], 60), repr(float(scale)), str(k), repr(float(x[i]))]))
    return rows

def main() -> None:
    """Write both types; no existing fixture or manifest is changed."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (f"# gen_round_trip.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; O 60/S 150 digits\n"
                  "# |y-o| <= k eps scale; scale=|o|+sum|a do/da|; k power of two >=16, "
                  "4x float-mirror error; X numpy float64; S fixed-point root\n"
                  "# function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n")
        rows = []
        for name, matrix in cases():
            exact = [matrix[i, j] for i, j in ((0, 0), (0, 1), (1, 0), (1, 1))]
            if abs((exact[0] + exact[3]) / 2) < 1 and exact[1]:
                independent(exact, oracle(exact))
            rows.extend(row_data(name, matrix, dtype))
        (ROOT / "tests" / "data" / f"round_trip{suffix}.tsv").write_text(
            header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
