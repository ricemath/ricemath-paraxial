"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

The inputs come from the fixture inputs by a fixed perturbation (inside the main range, near
the range ends the fixtures hold) plus explicit inputs on each side of the regime changes
(cavity stability, thin lens at infinity). The oracle values come from tools/oracle (route O,
mpmath); the column `x` is the route X value (numpy), or `-`. No reference value is typed.
Run: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]
"""

import argparse
import importlib.util
import math
import pathlib
import platform
import sys
from types import ModuleType

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
ORACLE = ROOT / "tools" / "oracle"
PER_FUNCTION = 5


def load(name: str) -> ModuleType:
    """Load a module of tools/oracle by path."""
    sys.path.insert(0, str(ORACLE))
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def fixture_inputs(name: str) -> tuple[dict[str, list[list[float]]], set[tuple[str, tuple]]]:
    """Return the valid input rows per function and the set of all fixture inputs."""
    valid: dict[str, list[list[float]]] = {}
    seen: set[tuple[str, tuple]] = set()
    path = ROOT / "tests" / "fixtures" / name
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith(("#", "function\t")):
            continue
        f = line.split("\t")
        a = [float(v) for v in f[2].split(";")] if f[2] != "-" else []
        seen.add((f[0], tuple(a)))
        if f[3] == "-" and a and a not in valid.setdefault(f[0], []):
            valid[f[0]].append(a)
    return valid, seen


def extra_rows() -> dict[str, list[list[float]]]:
    """Return inputs on each side of a regime change, never reference results."""
    rows: dict[str, list[list[float]]] = {}
    for g in (1 - 3e-6, 1 + 3e-6, 3e-6, -3e-6):  # edges of the stable region, g1 = g2 = g
        c = (1 - g) / 1.3
        for name in ("cavity_waist", "mirror_spot_radii"):
            rows.setdefault(name, []).append([1.3, c, c, 1.064e-6])
        rows.setdefault("gouy_phase_one_pass", []).append([1.3, c, c])
        rows.setdefault("g_parameter", []).append([1.3, c])
    for f in (1e5, -1e5, 3e-3, -3e-3):  # thin lens: far image and near focus
        for d in (f * 1.0000003, f * 0.9999997):
            rows.setdefault("thin_lens_image", []).append([f, d])
    return rows


def overflow_rows() -> dict[str, list[float]]:
    """Finite typed answers where direct f32 squares/products overflow."""
    return {
        "beam_radius": [.0023, .7, 1e23],
        "wavefront_curvature": [1e23, 1e23],
        "transform_q": [1, 0, -.4, 1, 1e23, 1e23],
        "thin_lens_image": [1e13, 1e29],
        "waist_from_beam": [2e-20, 1e33, 1e-6, 1.1],
    }


def add_overflow_rows(gen: object, specs: dict, typ: object, seen: set) -> None:
    """Append hard cases without changing the ordinary fresh-point selection."""
    for name, raw in overflow_rows().items():
        ar = [typ.r(v) for v in raw]
        assert (name, tuple(ar)) not in seen
        gen.add(name, specs[name], ar)


def chromatic_rows(j: int, scalar: object) -> None:
    """Synthetic chromatic cases, using the extension generator definitions."""
    u = j + 1
    for name, a, formula, fields in (
        ("abbe_number", [1.43+.013*j, 1.47+.012*j, 1.41+.011*j],
         lambda a: [(a[0]-1)/(a[1]-a[2])], ["value"]),
        ("partial_dispersion", [1.46+.012*j, 1.42+.011*j, 1.49+.013*j, 1.40+.01*j],
         lambda a: [(a[0]-a[1])/(a[2]-a[3])], ["value"]),
        ("axial_colour", [(-1)**j*.73*u, 37+3*j], lambda a: [a[0]/a[1]], ["value"]),
        ("achromat_powers", [(-1)**j*.37*u, 63+2*j, 27+3*j],
         lambda a: [a[0]*a[1]/(a[1]-a[2]), -a[0]*a[2]/(a[1]-a[2])], ["p1", "p2"]),
        ("secondary_spectrum", [.79*u, .31+.02*j, 67+j, .29, 29+j],
         lambda a: [a[0]*(a[1]-a[3])/(a[2]-a[4])], ["value"])):
        scalar(name, a, formula, fields)


def matching_rows(mm: ModuleType, j: int, dtype: type, out: list[str]) -> None:
    """Normalize matching outputs and verify the independent reconstructed waist."""
    u = j + 1
    for name, a in (
        ("mode_overlap", [-.37*u, .61*u, .23*u, 1.17*u]),
        ("mode_matching_distances", [.00023*u, .00017*u, 3.7*u*u, 7.3e-7, 1.13])):
        f = mm.row(name, j, tuple(a), dtype).split("\t")
        if name == "mode_matching_distances":
            # X gives reconstructed radius/position, not the distances.
            am = list(map(mp.mpf, map(float, map(dtype, a))))
            check = mm.independent(am, mm.oracle(am))
            assert abs(check[0] - am[1]) < mp.mpf("1e-45")
            assert abs(check[1]) < mp.mpf("1e-45")
        for i, field in enumerate(["value"] if name == "mode_overlap" else ["d1", "d2"]):
            x = f[7].split(";")[i] if name == "mode_overlap" else "-"
            out.append("\t".join([name, field, f[2], f[3], f[4].split(";")[i],
                f[5].split(";")[i], f[6], x]))


def grin_power_rows(j: int, scalar: object, out: list[str]) -> None:
    """Fresh GRIN matrices and repeated products with discrete exponents."""
    u = j + 1
    length, gradient = -.27*u, .41*u
    def grin(a: list) -> list:
        length, g = a
        x = length*g
        sin, cos = (mp.sin, mp.cos) if isinstance(length, mp.mpf) else (np.sin, np.cos)
        return [cos(x), sin(x)/g, -g*sin(x), cos(x)]
    scalar("grin_medium", [length, gradient], grin, ["a", "b", "c", "d"])
    def power(a: list, n: int = j+2) -> list:
        m = [a[:2], a[2:]]
        r = [[1, 0], [0, 1]]
        for _ in range(n):
            r = [[sum(m[i][k]*r[k][h] for k in range(2)) for h in range(2)] for i in range(2)]
        return [v for row in r for v in row]
    start = len(out)
    scalar("matrix_power", [1, .037*u, -.029*u, 1-.037*.029*u*u], power, ["a", "b", "c", "d"])
    for i in range(start, len(out)):
        f = out[i].split("\t")
        f[2] += ";" + str(j+2)
        out[i] = "\t".join(f)


def extension_rows(dtype: type) -> list[str]:
    """Five new input sets per extension function; reuse the extension oracle routes.

    C9 rows are normalized to the scalar fresh-point layout. Discrete orders and
    powers remain integers; Seidel slice groups retain their comma separators.
    """
    mm, rt, m2, rr, ss, tl, si = (load("gen_" + name) for name in (
        "mode_matching", "round_trip", "m2_beam", "real_ray", "system_seidel",
        "thin_lens_seidel", "system_image"))
    out = []

    def c9(rows: list[str]) -> None:
        for row in rows:
            f = row.split("\t")
            out.append("\t".join([*f[:5], *f[6:9]]))

    def scalar(name: str, raw: list, formula: object, fields: list[str]) -> None:
        # Continuous-input C8 scale and a typed mirror, independent of Rust.
        a = [mp.mpf(float(dtype(v))) for v in raw]
        o, y = formula(a), formula([dtype(float(v)) for v in a])
        x = formula([np.float64(float(v)) for v in a])
        for i, value in enumerate(o):
            scale = abs(value) + sum(abs(v * mp.diff(lambda z, j=j, i=i: formula(
                [z if k == j else w for k, w in enumerate(a)])[i], v))
                for j, v in enumerate(a))
            scale = max(scale, mp.mpf("1e-100"))
            units = abs(mp.mpf(float(y[i])) - value) / (float(np.finfo(dtype).eps) * scale)
            k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * units)))))
            out.append("\t".join([name, fields[i], ";".join(repr(float(v)) for v in a),
                "-", mp.nstr(value, 60), repr(float(scale)), str(k), repr(float(x[i]))]))

    for j in range(5):
        u = j + 1
        # Both signs, unequal indices, asymmetric modes and nonzero ray slopes.
        matching_rows(mm, j, dtype, out)
        t, b = mp.mpf(".13") * u, mp.mpf(".73") * (-1)**j
        c9(rt.row_data("fresh", [t, b, (t*t-1)/b, t], dtype))
        for name in m2.FUNCTIONS:
            a = [.00031*u, 8.7e-7, 1.21, 1.3+.4*j] if name in m2.FUNCTIONS[:2] else [
                .73*u, -.29*u, j+2, j+1 if name == m2.FUNCTIONS[2] else -j-1]
            c9([m2.row(name, "value", tuple(a), dtype)])
        c9(rr.row_data("fresh", list(map(mp.mpf, [
            .17*(-1)**j, 1.07, 1.63, .11*u, -.023*u])), dtype))
        scalar("real_transfer", [.43*u, -.19*u, .071*u],
               lambda a: [a[1]+a[0]*a[2], a[2]], ["height", "slope"])
        for i, name in enumerate(["system_image", "matrix_from_cardinal"]):
            a = [1, .073*u, -.61*u, 1-.073*.61*u*u, .29*u] if i == 0 else [
                (-1)**j*.67*u, -.13*u, .21*u, 1.07, 1.43]
            scalar(name, a, lambda a, i=i: si.closed(i, a),
                   ["distance", "magnification"] if i == 0 else ["a", "b", "c", "d"])
        # Chromatic closed forms from gen_chromatic's synthetic-index definitions.
        chromatic_rows(j, scalar)
        grin_power_rows(j, scalar, out)
        c9(ss.rows([[.013*u, -.019*u], [1.07, 1.53, 1.11], [-.23*u],
                    [.37, -.017*u], [-.11, .031*u]], "system_seidel", dtype))
        c9(ss.rows([[.13*u, -.17, .23, -.31, .41], [-.27*u]], "stop_shift_seidel", dtype))
        c9(tl.rows([(-1)**j*.17, 1.43+.07*j, -.73+.31*j, -.41+.17*j, .61, -.13*u], dtype))
        c9(tl.rows([1.47+.03*j, -.37*u], dtype, stationary=True))
    return out


def main() -> None:
    """Write the file."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    p.add_argument("--upstream-src", default=None)
    opt = p.parse_args()
    upstream = "none"
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    gf = load("gen_fixtures")
    upstream = np.__version__ if opt.upstream_src else "none"
    specs = gf.build_specs()
    out = []
    for typ, fname in ((gf.Typ(np.float64), "values.tsv"), (gf.Typ(np.float32), "values_f32.tsv")):
        valid, seen = fixture_inputs(fname)
        seen_r = {(n, tuple(typ.r(v) for v in a)) for n, a in seen}
        extra = extra_rows()
        gen = gf.Gen(typ)
        rng = np.random.default_rng(20261206)
        for name, spec in specs.items():
            base = valid.get(name, [])
            cands = []
            for a in base:
                u = [rng.uniform(0.55, 1.8) for _ in a]
                cands.append([
                    v * k if v != 0 else rng.choice([-1, 1]) * 1e-3
                    for v, k in zip(a, u, strict=True)
                ])
            rng.shuffle(cands)
            cands = extra.get(name, [])[:4] + cands
            chosen = []
            for a in cands:
                ar = [typ.r(v) for v in a]
                key = (name, tuple(ar))
                if key in seen_r or ar in chosen or spec.check(ar) is not None:
                    continue
                chosen.append(ar)
                if len(chosen) == PER_FUNCTION + (1 if name in extra else 0):
                    break
            for ar in chosen:
                gen.add(name, spec, ar)
        add_overflow_rows(gen, specs, typ, seen_r)
        for row in gen.rows:
            row.k = 16 if row.o is None else max(16, 2 ** int(np.ceil(np.log2(
                max(1.0, 4 * gen.mirror_err[row.function])))))
            o = "-" if row.o is None else mp.nstr(row.o, 17)
            out.append("\t".join([
                "f32" if typ.is_f32 else "f64", row.function, row.variant,
                ";".join(repr(float(v)) for v in row.args), row.error, o,
                "-" if row.o is None else repr(float(row.scale)),
                "-" if row.o is None else str(row.k),
                "-" if row.x is None else repr(float(row.x))]))
        with mp.workdps(60), np.errstate(all="ignore"):
            kind = "f32" if typ.is_f32 else "f64"
            out.extend(kind + "\t" + row for row in extension_rows(typ.d))
    head = (f"# generator: tools/sverif/fresh_points.py {opt.date} mpmath {mp.__version__}"
            f" numpy {np.__version__} Python {platform.python_version()} O 60 digits"
            f" upstream {upstream}\n"
            "# Extension rows: five inputs/function/type; scalar output fields; k eps scale; "
            "C8 continuous derivative scales, k>=16 and >=4x typed mirror error; "
            "X independent of Rust.\n"
            "# Extension oracle generators: mode_matching, system_image, round_trip, m2_beam, "
            "chromatic, grin_power, real_ray, system_seidel, thin_lens_seidel.")
    cols = "type\tfunction\tvariant\targs\terror\to\tscale\tk\tx"
    dest = ROOT / "tests" / "sverif" / "generated"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "fresh_points.tsv").write_text("\n".join([head, cols, *out]) + "\n", encoding="utf-8")
    print(f"{len(out)} rows")


if __name__ == "__main__":
    main()
