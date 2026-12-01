"""Generate system Seidel references from independent high precision and float routes."""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

FIELDS = ["spherical", "coma", "astigmatism", "petzval", "distortion"]
ROOT = pathlib.Path(__file__).resolve().parents[2]


def shift(s: list, e: object) -> list:
    """Evaluate the polynomial stop-shift relations."""
    a, b, c, d, f = s
    return [a, b + e*a, c + 2*e*b + e*e*a, d,
            f + e*(3*c + d) + 3*e*e*b + e*e*e*a]


def system(groups: list, *, stable: bool = False) -> list:
    """Sum surface forms and trace rays, with an optional typed float mirror."""
    cs, ns, gs, marginal, chief = groups
    h, u = marginal
    hb, ub = chief
    zero = h * 0
    sums = [zero] * 5
    for j, c in enumerate(cs):
        n, n2 = ns[j:j+2]
        a, ab = n*(h*c + u), n*(hb*c + ub)
        up, ubp = ((n-n2)*c/n2)*h + (n/n2)*u, ((n-n2)*c/n2)*hb + (n/n2)*ub
        if stable:
            nn = n*n2
            dn = (n-n2)/nn
            dn2 = ((n-n2)*(n+n2))/(nn*nn)
            du = a*dn2 - (h*c)*dn
        else:
            dn, dn2 = 1/n2 - 1/n, 1/(n2*n2) - 1/(n*n)
            du = up/n2 - u/n
        lag, hab = ab*h - a*hb, h*ab
        surface = [-(a*a*h*du), -(a*ab*h*du), -(ab*ab*h*du), -(lag*lag*c*dn),
                   ab*hb*c*((hab+hab)-hb*a)*dn - ab*ab*ab*h*dn2]
        sums = [x+y for x, y in zip(sums, surface, strict=True)]
        if j < len(gs):
            h, u, hb, ub = h+gs[j]*up, up, hb+gs[j]*ubp, ubp
    return sums


def cases() -> list:
    """Cover singlet, doublet, triplet, ten surfaces, centre incidence and empty input."""
    return [[[0.02, -0.03], [1, 1.5, 1], [0.4], [1, 0], [0.1, 0.05]],
            [[0.03, -0.02, -0.04], [1, 1.5, 1.6, 1], [0.2, 0.1], [1, -0.01], [0, 0.1]],
            [[0.02, -0.02]*3, [1, 1.5, 1, 1.6, 1, 1.7, 1], [0.2]*5,
             [0.5, 0.02], [-0.1, 0.03]],
            [[0.03, -0.02]*5, [1, 1.5]*5+[1], [0.1]*9, [1, 0], [0.2, 0.04]],
            [[0.02], [1, 1.5], [], [1, -0.02], [0.4, -0.1]],
            [[], [1], [], [1, 0], [0, 0.1]]]


def evaluate(flat: list, lengths: list, function: str) -> list:
    """Restore argument groups and evaluate one function for differentiation."""
    groups, start = [], 0
    for length in lengths:
        groups.append(flat[start:start+length])
        start += length
    return system(groups) if function == "system_seidel" else shift(groups[0], groups[1][0])


def rows(groups: list, function: str, dtype: type) -> list[str]:
    """Compute O, S, X and mirror-derived bounds without calling the Rust library."""
    typed = [[dtype(x) for x in g] for g in groups]
    args = ";".join(",".join(repr(float(x)) for x in g) for g in typed)
    am = [[mp.mpf(float(x)) for x in g] for g in typed]
    lengths = [len(g) for g in am]
    flat = [x for g in am for x in g]
    oracle = evaluate(flat, lengths, function)
    if function == "system_seidel":
        mirror = system(typed, stable=True)
        x = system([[np.float64(v) for v in g] for g in typed])
    else:
        mirror = shift(typed[0], typed[1][0])
        x = shift([np.float64(v) for v in typed[0]], np.float64(typed[1][0]))
    result = []
    for i, value in enumerate(oracle):
        def component(t: object, j: int, i: int = i) -> object:
            aa = flat.copy()
            aa[j] = t
            return evaluate(aa, lengths, function)[i]
        scale = abs(value) + sum(abs(a*mp.diff(lambda t, j=j: component(t, j), a))
                                 for j, a in enumerate(flat) if a)
        error = abs(mp.mpf(float(mirror[i])) - value)
        eps = mp.mpf(float(np.finfo(dtype).eps))
        k = max(16, math.ceil(4*error/(eps*scale))) if scale else 16
        assert abs(mp.mpf(float(x[i])) - value) <= mp.mpf("1e-6")*max(scale, 1)
        result.append("\t".join([function, FIELDS[i], args, "-", repr(float(value)),
                                 mp.nstr(value, 30), repr(float(scale)), str(k),
                                 repr(float(x[i]))]))
    return result


def errors(dtype: type) -> list[str]:
    """Generate invalid shapes, domains, rays, precedence and overflow rows."""
    huge = 1e200 if dtype is np.float64 else 1e30
    base = cases()[4]
    bad = []
    for group, replacement, error in [
        (0, [float("nan")], "curvatures"), (1, [], "indices"),
        (1, [1], "indices"), (1, [1, 1.5, 1], "indices"),
        (1, [0, 1.5], "indices"), (1, [1, float("inf")], "indices"),
        (2, [0], "gaps"), (3, [float("nan"), 0], "marginal"),
        (4, [0, float("inf")], "chief"), (0, [huge], "NoValue"),
    ]:
        gs = base.copy()
        gs[group] = replacement
        bad.append(("system_seidel", gs, error))
    gs = cases()[0]
    bad.append(("system_seidel", [gs[0], gs[1], [float("nan")], gs[3], gs[4]], "gaps"))
    bad.append(("system_seidel", [[float("nan")], [], [], [float("nan"), 0], [0, 0]],
                "curvatures"))
    for i in range(5):
        s = [1]*5
        s[i] = float("nan") if i % 2 else float("inf")
        bad.append(("stop_shift_seidel", [s, [0]], "NoValue"))
    bad += [("stop_shift_seidel", [[1]*5, [float("nan")]], "e"),
            ("stop_shift_seidel", [[1]*5, [huge]], "NoValue")]
    return ["\t".join([fn, "-", ";".join(",".join(str(v) for v in g) for g in gs),
                        err, "-", "-", "-", "-", "-"]) for fn, gs, err in bad]


def generate(date: str, dtype: type, suffix: str) -> None:
    """Write a deterministic fixture pair with precision and provenance headers."""
    output = [f"# gen_system_seidel.py version 1; date {date}; Python {platform.python_version()}",
              f"# mpmath {mp.__version__}; numpy {np.__version__}",
              f"# precision 60 digits; {dtype.__name__}",
              "# bound: abs(y-o) <= k eps scale; scale=abs(o)+sum(abs(a do/da))",
              "# k=max(16,ceil(4 mirror_error/(eps scale))); eps=2^-52 or 2^-23",
              "# O: surface sums; S: chief+E marginal trace equals polynomial shift at 60 digits",
              "# X: numpy float64 direct surface forms; P: single surface and inverse stop shift",
              "# args: semicolon-separated groups; comma-separated scalars; empty slices empty",
              "# function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"]
    for gs in cases():
        typed = [[mp.mpf(float(dtype(v))) for v in g] for g in gs]
        output += rows(gs, "system_seidel", dtype)
        s = system(typed)
        for e in [-2, -0.5, 0, 0.3, 1]:
            ee = mp.mpf(float(dtype(e)))
            shifted = [*typed[:4], [b+ee*a for a, b in zip(typed[3], typed[4], strict=True)]]
            assert all(abs(a-b) <= mp.mpf("1e-55") for a, b in
                       zip(system(shifted), shift(s, ee), strict=True))
            output += rows([[float(v) for v in s], [e]], "stop_shift_seidel", dtype)
    output += errors(dtype)
    (ROOT / "tests" / "data" / f"system_seidel{suffix}.tsv").write_text(
        "\n".join(output)+"\n", encoding="utf-8")


def main() -> None:
    """Generate both formats for the explicitly supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, np.float64, "")
    generate(args.date, np.float32, "_f32")


if __name__ == "__main__":
    main()
